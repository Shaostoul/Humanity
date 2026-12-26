//! YOUR GHOST: YOUR OWN BODY WHILE YOU ARE OUTSIDE IT (2026-12-26, docs/design/bodies-from-bones.md; astral projection
//! and the film of the arrival). Whoever flies a ghost says every frame where its eyes are and how it looks
//! ([`Told`]); this file has the person's own body stand there (engine/animation.rs, `FigureKey::Ghost`), keeps the
//! sparks that come off its skin and the mist round it, and hands the whole to the pass that draws it
//! (renderer/ghost_pass.rs). How it looks and what its hands do is data/characters/ghost.ron.
//!
//! NOTHING HERE IS COUNTED FROM THE SHIP. Its eyes are told from the camera and everything else from its eyes, in metres,
//! so 55 kilometres out its hands stand as still as aboard.
//!
//! From its own eyes one sees its two forearms; from outside the whole of it, which fades as the camera comes near. What
//! else belongs to it (the smoke behind it) reads [`Seen`].

use glam::{Mat4, Quat, Vec3};
use humanity_animation::ghost::{ArmSeen, GhostDef};

use super::animation::{facing_of_turn, FigureKey, Person};
use super::state::EngineState;
use crate::renderer::ghost_pass::{Arm, Dot, Ghost, Skin};

/// The camera is in its head from this near, metres.
const IN_ITS_HEAD_M: f32 = 0.1;
/// From inside, the whole of it has gone by the first distance and is all there from the second, metres.
const LEAVES_THE_HEAD_M: (f32, f32) = (0.1, 0.9);
/// One of so many points of the skin can give off a spark.
const SKIN_STEP: usize = 16;

/// One ghost, as whoever flies it says it each frame. Directions and places are the world's, lengths metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    /// Its eyes from the camera; nothing when the camera looks out of them.
    pub from_camera: Vec3,
    /// The way it looks, and which way is up for it.
    pub ahead: Vec3,
    pub up: Vec3,
    /// The way it flies, and how fast for the eye, 0 to 1 (never its true speed: that is kilometres a second).
    pub way: Vec3,
    pub pace: f32,
    /// The flight's marks (`enter`, `touch`, …: data/characters/ghost.ron) and the second of each, and the second now.
    pub marks: Vec<(String, f32)>,
    pub t: f32,
    /// How far ahead of its eyes something flat stands that its hands must not go through.
    pub glass_m: Option<f32>,
    /// Where the sparks run to as it sinks into its body, from its eyes; without it, a little ahead and below.
    pub sleeper: Option<Vec3>,
    /// The colour its person chose for it; without one, the file's.
    pub color: Option<[f32; 3]>,
    /// How much of it is there, 0 to 1.
    pub there: f32,
}

/// Where the ghost is this frame, for whatever else belongs to it. Places are from its eyes, in the world's directions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub eyes_from_camera: Vec3,
    /// Its own (left, up, ahead) in the world.
    pub turn: Quat,
    pub chest: Vec3,
    pub hips: Vec3,
    /// The middle between its ankles.
    pub feet: Vec3,
    /// Its left and right wrist.
    pub hands: [Vec3; 2],
    pub way: Vec3,
    pub pace: f32,
    pub there: f32,
    pub color: [f32; 3],
}

/// The body as engine/animation.rs stood it this frame.
pub(crate) struct Stood {
    pub turn: Quat,
    pub scale: f32,
    /// Its eyes in the mesh's own space.
    pub eyes: Vec3,
    /// Its arms, from its own eyes; None for the whole of it.
    pub arms: Option<[ArmSeen; 2]>,
    /// From its eyes, in its own directions.
    pub chest: Vec3,
    pub hips: Vec3,
    pub feet: Vec3,
    pub hands: [Vec3; 2],
    pub pieces: Vec<(usize, usize)>,
    /// Points of its skin from its eyes, in the world's directions.
    pub skin: Vec<Vec3>,
}

impl Stood {
    /// The mesh to metres from its eyes, in the world's directions.
    pub(crate) fn from_eyes(turn: Quat, scale: f32, eyes: Vec3) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(scale), turn, -(turn * (eyes * scale)))
    }
}

/// A spark or a wisp in the air, from the ghost's eyes in the world's directions.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Flying {
    at: Vec3,
    v: Vec3,
    age: f32,
    lives: f32,
    wide: f32,
    color: [f32; 3],
    bright: f32,
}

/// The showcase's own ghost, to look at one without a flight.
#[derive(Debug, Clone, PartialEq, Default)]
struct Tried {
    marks: Vec<(String, f32)>,
    /// Held at this second; None runs on.
    at: Option<f32>,
    t: f32,
}

/// The ghost, and what flies round it.
#[derive(Default)]
pub struct Ghosts {
    /// Said anew each frame by whoever flies one; taken when it is drawn.
    pub told: Option<Told>,
    /// Where it is this frame.
    pub seen: Option<Seen>,
    /// To draw this frame.
    pub(crate) drawn: Vec<Ghost>,
    pub(crate) stood: Option<Stood>,
    now: Option<Told>,
    sparks: Vec<Flying>,
    mist: Vec<Flying>,
    owed: [f32; 2],
    /// How much of the way to the sleeper the sparks have been brought, as it sinks.
    home: f32,
    drifted: f32,
    dice: u32,
    tried: Option<Tried>,
    tried_away_m: f32,
    tried_glass_m: Option<f32>,
}

impl Ghosts {
    /// The next of a row of numbers from 0 to 1 that look like chance.
    fn chance(&mut self) -> f32 {
        let mut x = self.dice.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.dice = x;
        (x >> 8) as f32 / 16_777_216.0
    }

    fn any_way(&mut self) -> Vec3 {
        let mut one = || self.chance() * 2.0 - 1.0;
        Vec3::new(one(), one(), one()).normalize_or(Vec3::Y)
    }

    /// {"ghost":"enter=0,touch=4@5.2"}: the marks and their seconds, held at 5.2 seconds; without the @ it runs on from now.
    /// "off" takes it away.
    pub fn try_marks(&mut self, said: &str) {
        let (marks, at) = said.split_once('@').map_or((said, None), |(m, at)| (m, at.trim().parse().ok()));
        let marks: Vec<(String, f32)> = marks.split(',').filter_map(|m| m.split_once('=')).filter_map(|(m, s)| Some((m.trim().to_string(), s.trim().parse().ok()?))).collect();
        self.tried = (!marks.is_empty()).then_some(Tried { marks, at, t: 0.0 });
    }

    /// {"ghost_away":"3"}: it flies this far ahead of the camera; 0 looks out of its eyes.
    pub fn try_away(&mut self, m: f32) {
        self.tried_away_m = m.clamp(0.0, 100.0);
    }

    /// {"ghost_glass":"0.5"}: a pane this far ahead of its eyes; 0 is none.
    pub fn try_glass(&mut self, m: f32) {
        self.tried_glass_m = (m > 0.0).then_some(m);
    }
}

/// Before the people are gathered: this frame's ghost, from whoever flies one or from the showcase.
pub(crate) fn begin(state: &mut EngineState, dt: f32) {
    let (ahead, up) = (state.camera.view_dir(), state.camera.view_matrix().row(1).truncate());
    let g = &mut state.ghost;
    g.stood = None;
    g.seen = None;
    g.drawn.clear();
    let tried = g.tried.as_mut().map(|tried| {
        tried.t += dt;
        // A flight past: to its left, a little toward what it looks at.
        let left = up.cross(ahead).normalize_or(Vec3::X);
        let (s, c) = 73.0_f32.to_radians().sin_cos();
        Told {
            from_camera: ahead * g.tried_away_m,
            ahead,
            up,
            way: left * s + ahead * c,
            pace: 0.7,
            marks: tried.marks.clone(),
            t: tried.at.unwrap_or(tried.t),
            glass_m: g.tried_glass_m,
            sleeper: None,
            color: None,
            there: 1.0,
        }
    });
    g.now = g.told.take().or(tried).filter(|t| t.there > 0.0 && t.ahead.length_squared() > 1e-6);
    if g.now.is_none() {
        g.sparks.clear();
        g.mist.clear();
    }
}

/// Whether the camera looks out of its eyes.
fn from_inside(told: &Told) -> bool {
    told.from_camera.length() < IN_ITS_HEAD_M
}

/// Its own (left, up, ahead) in the world.
fn turn(told: &Told, def: &GhostDef) -> Quat {
    let ahead = told.ahead.normalize_or(Vec3::NEG_Z);
    if !from_inside(told) {
        return def.lies(told.way, told.pace, ahead);
    }
    let left = told.up.cross(ahead).normalize_or(Vec3::X);
    Quat::from_mat3(&glam::Mat3::from_cols(left, ahead.cross(left), ahead)).normalize()
}

/// The ghost among the people to stand: `me` as the player is, in what they wear.
pub(crate) fn person(state: &EngineState, def: &GhostDef, mut me: Person) -> Option<Person> {
    let told = state.ghost.now.as_ref()?;
    let turn = turn(told, def);
    // A person is stood by which way is up for them and which way they face about it; at no place in particular, since
    // it is drawn from the camera.
    me.key = FigureKey::Ghost;
    me.up = turn * Vec3::Y;
    me.facing = facing_of_turn(super::animation::body_rotation(me.up, 0.0).inverse() * turn);
    me.feet = Vec3::ZERO;
    me.look = (!from_inside(told)).then(|| told.ahead.normalize_or(Vec3::NEG_Z) * 200.0);
    Some(me)
}

/// Its body put into its pose: from inside its arms, from outside the whole of it.
pub(crate) fn pose(state: &Ghosts, def: &GhostDef, who: &humanity_animation::poses::Figure, pose: &mut humanity_animation::Pose, model: &mut Vec<Mat4>) -> (Option<[ArmSeen; 2]>, Vec3) {
    use humanity_animation::poses::Side;
    let Some(told) = state.now.as_ref() else { return (None, Vec3::ZERO) };
    if !from_inside(told) {
        return (None, def.whole(who, pose, model));
    }
    let places = [Side::Left, Side::Right].map(|side| def.place(side, &told.marks, told.t));
    let (arms, eyes) = def.hold(who, places, told.t, told.glass_m, pose, model);
    (Some(arms), eyes)
}

/// How far along an arm a point of the skin is, from its fingertips (0) to its elbow (1); None for the rest of the body.
fn along(arm: &Arm, p: Vec3, forearm_m: f32) -> Option<f32> {
    let fore = (arm.elbow - arm.wrist).normalize_or_zero();
    let behind = (p - arm.wrist).dot(fore);
    let off = p.distance(arm.wrist + fore * behind.max(0.0));
    let whole = arm.elbow - arm.fingertip;
    (behind < forearm_m && off < if behind > 0.0 { 0.09 } else { 0.24 }).then(|| ((p - arm.fingertip).dot(whole) / whole.length_squared().max(1e-6)).clamp(0.0, 1.0))
}

/// After the people stand: its sparks and its mist one step on, and all of it ready to draw.
pub(crate) fn finish(state: &mut EngineState, dt: f32) {
    let Some(lib) = state.animation.library() else { return };
    if let Some(def) = lib.ghost.as_ref() {
        step(&mut state.ghost, def, dt);
    }
}

fn step(g: &mut Ghosts, def: &GhostDef, dt: f32) {
    let (Some(told), Some(stood)) = (g.now.clone(), g.stood.take()) else { return };
    let color = told.color.unwrap_or([def.skin.color.0, def.skin.color.1, def.skin.color.2]);
    let (way, pace) = (told.way.normalize_or_zero(), told.pace.clamp(0.0, 1.0));
    let ahead = told.ahead.normalize_or(Vec3::NEG_Z);
    let arms = stood.arms.map(|arms| arms.map(|a| Arm { wrist: stood.turn * a.wrist, elbow: stood.turn * a.elbow, fingertip: stood.turn * a.fingertip, there: a.there, gone: a.gone }));
    let there = told.there.clamp(0.0, 1.0)
        * if arms.is_some() {
            1.0
        } else {
            ((told.from_camera.length() - LEAVES_THE_HEAD_M.0) / (LEAVES_THE_HEAD_M.1 - LEAVES_THE_HEAD_M.0)).clamp(0.0, 1.0)
        };
    g.drifted = (g.drifted + def.skin.veil_mps * dt).rem_euclid(1000.0);

    // Where sparks come from: the skin of each hand and what is seen of its forearm, or all of it.
    let sources: Vec<(Vec<Vec3>, f32, f32, f32)> = match &arms {
        Some(arms) => arms
            .iter()
            .map(|arm| {
                // What has gone gives off none; what is going gives off more the faster it goes.
                let left = |p: &&Vec3| along(arm, **p, def.forearm_m.1).is_some_and(|a| a > arm.gone * 1.1 - 0.1);
                let going = if arm.gone > 0.0 && arm.gone < 1.0 { 5.0 } else { 1.0 };
                (stood.skin.iter().filter(left).copied().collect(), def.sparks.from_a_hand * going, arm.there, arm.gone)
            })
            .collect(),
        None => vec![(stood.skin.clone(), def.sparks.from_the_body, there, 0.0)],
    };
    let sleeper = told.sleeper.unwrap_or(ahead * 0.35 - told.up.normalize_or(Vec3::Y) * 0.07);
    let going = sources.iter().map(|s| s.3).fold(0.0, f32::max);
    let up = told.up.normalize_or(Vec3::Y);
    let s = &def.sparks;
    for (k, (skin, rate, part, _)) in sources.iter().enumerate() {
        if skin.is_empty() || *part <= 0.0 {
            continue;
        }
        g.owed[k] = (g.owed[k] + rate * part * dt).min(200.0);
        while g.owed[k] >= 1.0 {
            g.owed[k] -= 1.0;
            let at = skin[((g.chance() * skin.len() as f32) as usize).min(skin.len() - 1)];
            let out = (at - ahead * at.dot(ahead) - up * at.dot(up)).normalize_or_zero();
            let size = g.chance();
            let other = g.chance() * 100.0 < s.other_of_100;
            let flying = Flying {
                at: at + g.any_way() * 0.004,
                v: up * s.up * (0.6 + 0.7 * g.chance()) + out * s.out - way * (s.back * pace) + g.any_way() * 0.02,
                // A frame long enough for several must not let them all out at once.
                age: g.chance() * dt,
                lives: s.lives_s * (0.75 + 0.5 * g.chance()),
                wide: s.wide_m.0 + (s.wide_m.1 - s.wide_m.0) * size * size,
                color: if other { [s.other.0, s.other.1, s.other.2] } else { color },
                bright: part * (0.35 + 0.65 * g.chance()),
            };
            g.sparks.push(flying);
        }
    }
    let m = &def.mist;
    let from: Vec<Vec3> = sources.iter().filter(|s| s.2 > 0.0).flat_map(|s| s.0.iter().copied()).collect();
    if !from.is_empty() && going <= 0.0 {
        let whole = def.mist.wisps as usize;
        while g.mist.len() < whole {
            let at = from[((g.chance() * from.len() as f32) as usize).min(from.len() - 1)];
            // The first ones are of every age, so the mist does not come in all at once and go all at once.
            let lives = m.lives_s * (0.7 + 0.6 * g.chance());
            let flying = Flying {
                at: at + g.any_way() * (m.off_the_skin_m * g.chance()),
                v: g.any_way() * 0.02 - way * (m.back * pace),
                age: if g.mist.len() + 2 < whole { g.chance() * lives } else { 0.0 },
                lives,
                wide: m.wide_m.0 + (m.wide_m.1 - m.wide_m.0) * g.chance(),
                color: [m.color.0, m.color.1, m.color.2],
                bright: m.glows * (0.5 + 0.5 * g.chance()),
            };
            g.mist.push(flying);
        }
    }
    let glass = told.glass_m;
    // As it sinks, they run together into the sleeper, and are all there when it has gone (but not in one point).
    let home = 0.9 * going;
    let nearer = ((home - g.home) / (1.0 - g.home)).clamp(0.0, 1.0);
    g.home = home;
    let step = |f: &mut Flying, runs_home: bool| {
        f.age += dt;
        if runs_home && going > 0.0 {
            f.at = f.at.lerp(sleeper, nearer);
            f.v *= 1.0 - (dt * 7.0 * going).min(1.0);
        }
        f.at += f.v * dt;
        if let Some(glass) = glass {
            let past = f.at.dot(ahead) - (glass - 0.004);
            if past > 0.0 {
                f.at -= ahead * past;
                f.v -= ahead * f.v.dot(ahead);
            }
        }
        f.age < f.lives
    };
    g.sparks.retain_mut(|f| step(f, true));
    g.mist.retain_mut(|f| step(f, false));

    let dot = |f: &Flying, mist: bool| {
        let old = (f.age / f.lives).clamp(0.0, 1.0);
        let part = if mist { (std::f32::consts::PI * old).sin() * (1.0 - going) * there } else { (old / 0.12).min(1.0) * (1.0 - old).powf(1.3) * told.there.clamp(0.0, 1.0) };
        let lit = f.bright * part;
        Dot { at: (told.from_camera + f.at).to_array(), wide: f.wide, color: [f.color[0] * lit, f.color[1] * lit, f.color[2] * lit, f32::from(u8::from(mist))] }
    };
    let (mist, sparks) = (g.mist.iter().map(|f| dot(f, true)).collect(), g.sparks.iter().map(|f| dot(f, false)).collect());
    let place = |v: Vec3| stood.turn * v;
    g.seen = Some(Seen { eyes_from_camera: told.from_camera, turn: stood.turn, chest: place(stood.chest), hips: place(stood.hips), feet: place(stood.feet), hands: stood.hands.map(place), way, pace, there, color });
    g.drawn.push(Ghost {
        model: Mat4::from_translation(told.from_camera) * Stood::from_eyes(stood.turn, stood.scale, stood.eyes),
        pieces: stood.pieces,
        color,
        there,
        skin: {
            let s = def.skin;
            Skin { hides: s.hides, rim_hides: s.rim_hides, glows: s.glows, rim_glows: s.rim_glows, top_glows: s.top_glows, rim: s.rim, veils: s.veils, veil_m: s.veil_m, halo_m: s.halo_m, halo: s.halo }
        },
        drifted: g.drifted,
        fades_m: def.outside.fades_m,
        arms: arms.map(|arms| arms.map(|a| Arm { wrist: a.wrist + told.from_camera, elbow: a.elbow + told.from_camera, fingertip: a.fingertip + told.from_camera, ..a })),
        forearm_m: def.forearm_m,
        mist,
        sparks,
    });
}

/// Points of a posed body's skin that can give off a spark, from its eyes in the world's directions.
pub(crate) fn skin_points(model: &humanity_core::skin_data::SkinnedModelData, weights: &[(usize, f32)], rows: &[[f32; 4]], from_eyes: &Mat4) -> Vec<Vec3> {
    super::anchor_probe::skinned_drawn(model, weights, rows, from_eyes, SKIN_STEP)
}

#[cfg(test)]
#[path = "ghost_tests.rs"]
mod tests;
