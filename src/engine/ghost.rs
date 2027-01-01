//! YOUR GHOST: YOUR OWN BODY WHILE YOU ARE OUTSIDE IT (2026-12-26, docs/design/bodies-from-bones.md; astral projection
//! and the film of the arrival). Whoever flies a ghost says every frame where its eyes are and how it looks
//! ([`Told`]); this file has the person's own body stand there (engine/animation.rs, `FigureKey::Ghost`), keeps the
//! sparks that come off its skin (engine/ghost_skin.rs), and hands the whole to the pass that draws it
//! (renderer/ghost_pass.rs). How it looks and what its hands do is data/characters/ghost.ron.
//!
//! NOTHING HERE IS COUNTED FROM THE SHIP. Its eyes are told from the camera and everything else from its eyes, in metres,
//! so 55 kilometres out its hands stand as still as aboard.
//!
//! From its own eyes one sees its two forearms; from outside the whole of it, which fades as the camera comes near. What
//! else belongs to it (the star smoke) reads [`Seen`] and leaves from the same points as the sparks, [`Ghosts::skin`].

use glam::{Mat4, Quat, Vec2, Vec3};
use humanity_animation::ghost::{ArmSeen, GhostDef};

use super::animation::{facing_of_turn, FigureKey, Person};
use super::ghost_skin::SkinPoint;
use super::state::EngineState;
use crate::renderer::ghost_pass::{Arm, Dot, Ghost, Skin};

/// The camera is in its head from this near, metres.
pub(crate) const IN_ITS_HEAD_M: f32 = 0.1;
/// From inside, the whole of it has gone by the first distance and is all there from the second, metres.
const LEAVES_THE_HEAD_M: (f32, f32) = (0.1, 0.9);
/// No part of a body moves faster against its eyes, metres a second: what reads faster is a pose that jumped.
const FASTEST_MPS: f32 = 12.0;

/// One ghost, as whoever flies it says it each frame. Directions and places are the world's, lengths metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    /// Its eyes from the camera; nothing when the camera looks out of them.
    pub from_camera: Vec3,
    /// The way it looks, and which way is up for it.
    pub ahead: Vec3,
    pub up: Vec3,
    /// Where its head is while it hangs still, seen from outside. Aboard that is the floor's up; in a flight the floor is a ring's
    /// that turns, and up is the picture's.
    pub stands: Vec3,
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
    /// Lights that belong to it, from its eyes, in its own colour: the thread to its body (engine/astral_thread.rs).
    pub thread: Vec<Dot>,
}

/// Where the ghost is this frame, for whatever else belongs to it. Places are from its eyes, in the world's directions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub eyes_from_camera: Vec3,
    /// The middle between its ankles.
    pub feet: Vec3,
    pub up: Vec3,
    pub way: Vec3,
    pub pace: f32,
    pub there: f32,
}

/// The body as engine/animation.rs stood it this frame.
pub(crate) struct Stood {
    pub turn: Quat,
    pub scale: f32,
    /// Its eyes in the mesh's own space.
    pub eyes: Vec3,
    /// Its arms, from its own eyes; None for the whole of it.
    pub arms: Option<[ArmSeen; 2]>,
    /// The middle between its ankles, from its eyes in its own directions.
    pub feet: Vec3,
    pub pieces: Vec<(usize, usize)>,
    /// The points of its skin and the way out at each, from its eyes in the world's directions; the mesh they are on, and
    /// the square metres they stand for.
    pub skin: Vec<[Vec3; 2]>,
    pub skin_of: u64,
    pub skin_m2: f32,
}

impl Stood {
    /// The mesh to metres from its eyes, in the world's directions.
    pub(crate) fn from_eyes(turn: Quat, scale: f32, eyes: Vec3) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(scale), turn, -(turn * (eyes * scale)))
    }
}

/// A spark in the air, from the ghost's eyes in the world's directions.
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
    /// Said anew each frame by whoever flies one (engine/astral.rs); taken when it is drawn.
    pub told: Option<Told>,
    /// Where it is this frame.
    pub seen: Option<Seen>,
    /// The points of its skin that things come off this frame, spread evenly, any first so-many of them as well; none
    /// while there is no ghost. All of them stand for `skin_m2` square metres.
    pub skin: Vec<SkinPoint>,
    pub skin_m2: f32,
    /// Which mesh they are on, and whether it was seen from its own eyes.
    skin_of: (u64, bool),
    /// To draw this frame.
    pub(crate) drawn: Vec<Ghost>,
    pub(crate) stood: Option<Stood>,
    now: Option<Told>,
    sparks: Vec<Flying>,
    owed: [f32; 2],
    /// How much of the way to the sleeper the sparks have been brought, as it sinks.
    home: f32,
    drifted: f32,
    dice: u32,
    tried: Option<Tried>,
    tried_away_m: f32,
    tried_glass_m: Option<f32>,
    /// The panel put one out to look at, and takes it away when it closes.
    pub(crate) by_panel: bool,
    /// How far the camera stands back from it, metres (engine/cloud_panel.rs): 0 is out of its own eyes.
    pub(crate) back_m: f32,
    /// How fast it goes past, metres a second (0: it stands), and for how long it has.
    tried_goes: Option<(f32, f32)>,
    /// The effect that is looked at instead of the file's (data/effects_when.ron).
    pub(crate) tried_effect: Option<String>,
    /// It is all smoke (engine/ghost_smoke.rs): no skin, no sparks.
    pub(crate) all_smoke: bool,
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

    /// {"ghost_goes":"0"}: it stands, turned half toward the camera; {"ghost_goes":"4"}: it flies past from the one side to the other, so
    /// many metres a second, from now on; "" is as it was.
    pub fn try_goes(&mut self, m_s: Option<f32>) {
        self.tried_goes = m_s.map(|v| (v.clamp(0.0, 30.0), 0.0));
    }

    /// Whether it is one that is only looked at, and nobody's.
    pub(crate) fn is_tried(&self) -> bool {
        self.tried.is_some()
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
        let inside = g.tried_away_m < IN_ITS_HEAD_M;
        // Out of its own eyes it flies the way it looks.
        let way = if inside { ahead } else { left * s + ahead * c };
        let goes = g.tried_goes.as_mut().filter(|_| !inside).map(|(v, t)| {
            *t += dt;
            (*v, *t)
        });
        let stands = goes.is_some_and(|(v, _)| v <= 0.0);
        let past = goes.map_or(Vec3::ZERO, |(v, t)| way * (v * t - if v > 0.0 { 5.0 } else { 0.0 }));
        Told {
            from_camera: ahead * g.tried_away_m + past,
            ahead: if stands { left * 0.55 - ahead * 0.83 } else if goes.is_some() { way } else { ahead },
            up,
            stands: Vec3::Y,
            way,
            pace: if stands { 0.0 } else { 0.7 },
            marks: tried.marks.clone(),
            t: tried.at.unwrap_or(tried.t),
            glass_m: g.tried_glass_m,
            sleeper: None,
            color: None,
            there: 1.0,
            thread: Vec::new(),
        }
    });
    g.now = g.told.take().or(tried).filter(|t| t.there > 0.0 && t.ahead.length_squared() > 1e-6);
    if g.now.is_none() {
        g.sparks.clear();
        g.skin.clear();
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
        // `lies` knows one up, its own: the world is turned so that this is it, and back.
        let up = Quat::from_rotation_arc(Vec3::Y, told.stands.normalize_or(Vec3::Y));
        return up * def.lies(up.inverse() * told.way, told.pace, up.inverse() * ahead);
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

/// How far a point is from an arm's bones and its fingers, metres.
fn off(arm: &Arm, p: Vec3) -> f32 {
    let to = |a: Vec3, b: Vec3| p.distance(a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0));
    to(arm.fingertip, arm.wrist).min(to(arm.wrist, arm.elbow))
}

/// How far along an arm a point of the skin is, from its fingertips (0) to its elbow (1); None for the rest of the body.
fn along(arm: &Arm, p: Vec3, forearm_m: f32) -> Option<f32> {
    let fore = (arm.elbow - arm.wrist).normalize_or_zero();
    let behind = (p - arm.wrist).dot(fore);
    let off = p.distance(arm.wrist + fore * behind.max(0.0));
    let whole = arm.elbow - arm.fingertip;
    (behind < forearm_m && off < if behind > 0.0 { 0.09 } else { 0.24 }).then(|| ((p - arm.fingertip).dot(whole) / whole.length_squared().max(1e-6)).clamp(0.0, 1.0))
}

/// After the people stand: its skin and its sparks one step on, and all of it ready to draw.
pub(crate) fn finish(state: &mut EngineState, dt: f32) {
    state.ghost.all_smoke = crate::engine::ghost_smoke::all_smoke(state);
    let Some(lib) = state.animation.library() else { return };
    if let Some(def) = lib.ghost.as_ref() {
        step(&mut state.ghost, def, dt);
    }
}

fn step(g: &mut Ghosts, def: &GhostDef, dt: f32) {
    let (Some(told), Some(stood)) = (g.now.clone(), g.stood.take()) else {
        g.skin.clear();
        return;
    };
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

    // Its skin: how each point moves, and how much of the ghost is there. From its own eyes that is each hand and what is
    // seen of its forearm, without what has gone.
    let on = (stood.skin_of, arms.is_some());
    let moved = on == g.skin_of && g.skin.len() == stood.skin.len() && dt > 0.0;
    let mut of_arm = [Vec::new(), Vec::new()];
    let skin = stood.skin.iter().enumerate().map(|(k, &[at, out])| {
        let moves = if moved { ((at - g.skin[k].at) / dt).clamp_length_max(FASTEST_MPS) } else { Vec3::ZERO };
        let there = arms.as_ref().map_or(there, |arms| {
            let side = usize::from(off(&arms[1], at) < off(&arms[0], at));
            let arm = &arms[side];
            if along(arm, at, def.forearm_m.1).is_none_or(|a| a <= arm.gone * 1.1 - 0.1) {
                return 0.0;
            }
            of_arm[side].push(k);
            arm.there.clamp(0.0, 1.0)
        });
        SkinPoint { at, out, moves, there }
    });
    let skin = skin.collect::<Vec<_>>();
    (g.skin, g.skin_of, g.skin_m2) = (skin, on, stood.skin_m2);
    // How far apart they are: a spark starts anywhere round its point, not in the same place as the last one.
    let apart = (g.skin_m2 / g.skin.len().max(1) as f32).sqrt();

    // Where sparks come from: each hand, which gives off more while it is going, or all of it.
    let sources: Vec<(Vec<usize>, f32, f32, f32)> = match &arms {
        Some(arms) => arms
            .iter()
            .zip(of_arm)
            .map(|(arm, points)| {
                let going = if arm.gone > 0.0 && arm.gone < 1.0 { 5.0 } else { 1.0 };
                (points, def.sparks.from_a_hand * going, arm.there, arm.gone)
            })
            .collect(),
        None => vec![((0..g.skin.len()).collect(), def.sparks.from_the_body, there, 0.0)],
    };
    let sleeper = told.sleeper.unwrap_or(ahead * 0.35 - told.up.normalize_or(Vec3::Y) * 0.07);
    let going = sources.iter().map(|s| s.3).fold(0.0, f32::max);
    let up = told.up.normalize_or(Vec3::Y);
    let s = &def.sparks;
    for (k, (points, rate, part, _)) in sources.iter().enumerate() {
        if points.is_empty() || *part <= 0.0 || g.all_smoke {
            continue;
        }
        g.owed[k] = (g.owed[k] + rate * part * dt).min(200.0);
        while g.owed[k] >= 1.0 {
            g.owed[k] -= 1.0;
            let which = ((g.chance() * points.len() as f32) as usize).min(points.len() - 1);
            let p = g.skin[points[which]];
            let (a, b) = p.out.any_orthonormal_pair();
            let (round, aside) = (Vec2::from_angle(g.chance() * std::f32::consts::TAU), 0.5 * apart * g.chance().sqrt());
            let size = g.chance();
            let other = g.chance() * 100.0 < s.other_of_100;
            let flying = Flying {
                at: p.at + (a * round.x + b * round.y) * aside + p.out * 0.002,
                v: up * s.up * (0.6 + 0.7 * g.chance()) + p.out * s.out - way * (s.back * pace) + g.any_way() * 0.02,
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
    let glass = told.glass_m;
    // As it sinks, they run together into the sleeper, and are all there when it has gone (but not in one point).
    let home = 0.9 * going;
    let nearer = ((home - g.home) / (1.0 - g.home)).clamp(0.0, 1.0);
    g.home = home;
    g.sparks.retain_mut(|f| {
        f.age += dt;
        if going > 0.0 {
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
    });

    let dot = |f: &Flying| {
        let old = (f.age / f.lives).clamp(0.0, 1.0);
        let lit = f.bright * (old / 0.12).min(1.0) * (1.0 - old).powf(1.3) * told.there.clamp(0.0, 1.0);
        Dot { at: (told.from_camera + f.at).to_array(), wide: f.wide, color: f.color.map(|c| c * lit) }
    };
    let thread = told.thread.iter().map(|d| Dot {
        at: (told.from_camera + Vec3::from(d.at)).to_array(),
        wide: d.wide,
        color: std::array::from_fn(|k| d.color[k] * color[k] * told.there.clamp(0.0, 1.0)),
    });
    let sparks = g.sparks.iter().map(dot).chain(thread).collect();
    g.seen = Some(Seen { eyes_from_camera: told.from_camera, feet: stood.turn * stood.feet, up: told.up.normalize_or(Vec3::Y), way, pace, there });
    g.drawn.push(Ghost {
        model: Mat4::from_translation(told.from_camera) * Stood::from_eyes(stood.turn, stood.scale, stood.eyes),
        pieces: if g.all_smoke { Vec::new() } else { stood.pieces },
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
        sparks,
    });
}

#[cfg(test)]
#[path = "ghost_tests.rs"]
mod tests;
