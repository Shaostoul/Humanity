//! SMOKE WITH A BODY, AND STARS IN IT (2026-12-26, docs/design/visual-effects.md, "Smoke with a body"; assets/shaders/smoke.wgsl,
//! which draws it): a thick cloud that a moving point leaves behind. The first is the one that trails a player's ghost, dark purple with
//! tiny stars; a fire, an engine or an explosion can have one of its own from the same block.
//!
//! HOW IT HANGS ON THE MOVEMENT. The point leaves soft puffs in air that stands still ([`Trail`]). Told only which way it flies and how
//! fast that looks (`way`, `pace`), never a true speed, the air streams past it: fast, the puffs are strung out far behind; as it slows
//! they still have some of its speed and catch up with it, and wrap round it; when it stands they sink and turn slowly round its feet.
//! All places are metres from that point, so it is the same 50 kilometres from the ship.
//!
//! WHAT PUSHES IT is a [`Wave`]: a shell that grows, soft ahead of its edge and softer behind, with a few ripples after it. One
//! number from 0 to 1 for any place and time ([`Wave::at`]), the same here and in the shader, for whatever else the wave moves.

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Quat, Vec3};
use serde::Deserialize;

use super::camera::Camera;
use super::half_up::{self, HalfUp};
use super::light::RoomLight;
use super::particle_pool::{light_at, shines_from};
use super::smoke_form::{self, Form, Shape, Steady};

/// The most puffs at once: the shader's list.
pub const PUFFS: usize = 128;
/// The shader's CELLS, LIGHT_CELLS and PERIOD.
const CELLS: [u32; 3] = [128, 88, 88];
/// How many of them see the light together, along each side.
const LIGHT_CELL: u32 = 2;
const PERIOD_M: f32 = 6.0;
/// How fast it goes round one who stands, radians a second: once in twelve seconds.
const TURNS: f32 = 0.5;
/// How many dots the noise is along each side.
const NOISE: u32 = 64;
const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/smoke.wgsl"));

/// How a smoke looks and hangs: what the file of an effect says of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SmokeLook {
    /// When it begins to leave, seconds after its effect does, and for how long (0: as long as that goes on).
    pub at_s: f32,
    pub for_s: f32,
    /// What color it scatters light in, and the light of its own along its edges with how bright that is.
    pub color: (f32, f32, f32),
    pub edge_color: (f32, f32, f32),
    pub edge_light: f32,
    /// The light from behind and below, as a planet's and the stars' is: this share of the strongest one, so that all of its outline shows.
    pub behind_light: f32,
    /// How much a metre of its middle hides: 1 lets a third of the light through, 6 next to nothing.
    pub thick: f32,
    /// How much it curls, 0 to 2.
    pub curls: f32,
    /// How fast it goes round one who stands, 0 to 3.
    pub turns: f32,
    /// How many times finer its billows are than a big smoke's, 1 to 6, and how much in thin wisps comes off its skin, 0 to 4.
    pub finer: u32,
    pub wisps: f32,
    /// How wide a puff is when it leaves and how much wider it gets, metres, and how long it lasts.
    pub wide_m: f32,
    pub widens_m: f32,
    pub lasts_s: f32,
    /// How fast the air streams by at full pace, for the eye, metres a second.
    pub streams: f32,
    /// How much of the point's speed a puff has when it leaves, and how fast it loses that.
    pub carried: f32,
    pub slows_s: f32,
    /// How many stars are in it, their color, how bright they are, and how wide the widest is.
    pub stars: u32,
    pub star_color: (f32, f32, f32),
    pub star_light: f32,
    pub star_m: f32,
    /// How far round the eye it stays clear, for whoever is inside it.
    pub clear_m: f32,
    /// How much of what lies behind it the smoke off somebody's own body may hide from their own eyes, at most.
    pub own_hides: f32,
    /// How bright the light on it may be for the eye before it is held back (`Seen::held`): daylight is 3 to 4.
    pub most_light: f32,
    /// What it has the shape of (renderer/smoke_form.rs), and how far its billows bulge out of that, metres.
    pub shape: Shape,
    pub bulges_m: f32,
    /// How fast its stars run in their streams, how brightly they light the smoke from within, and the walls and the floor round it.
    pub flows: f32,
    pub inner_light: f32,
    pub room_light: f32,
    /// How bright the one star in the middle of a ball, or the door of a hollow, is beside the other gatherings.
    pub heart: f32,
    /// THE PLAIN SLIDERS (gui/effects_row.rs), each 1 as the rest of the file has it: how much cloud there is (the shape bigger and what trails
    /// it wider), how big its billows are, how much all of it glows, and how fast it all moves.
    pub cloud: f32,
    pub billows: f32,
    pub glow: f32,
    pub moves: f32,
    /// The stars that keep their places: each stands for something, a page of the app say.
    pub steady: Vec<Steady>,
}

impl Default for SmokeLook {
    fn default() -> Self {
        Self {
            at_s: 0.0,
            for_s: 0.0,
            color: (0.21, 0.065, 0.36),
            edge_color: (0.40, 0.11, 1.0),
            edge_light: 0.17,
            behind_light: 0.2,
            thick: 8.0,
            curls: 1.0,
            turns: 1.0,
            finer: 1,
            wisps: 1.0,
            wide_m: 0.36,
            widens_m: 0.60,
            lasts_s: 2.6,
            streams: 4.0,
            carried: 0.55,
            slows_s: 0.55,
            stars: 3200,
            star_color: (0.80, 0.78, 1.0),
            star_light: 9.0,
            star_m: 0.006,
            clear_m: 0.45,
            own_hides: 0.4,
            most_light: 4.0,
            shape: Shape::Trail,
            bulges_m: 0.06,
            flows: 1.0,
            inner_light: 1.0,
            room_light: 0.0,
            heart: 3.0,
            cloud: 1.0,
            billows: 1.0,
            glow: 1.0,
            moves: 1.0,
            steady: Vec::new(),
        }
    }
}

impl SmokeLook {
    /// The thin wisps that come off its skin: the same smoke, smaller and finer.
    pub fn of_wisps(&self) -> Self {
        Self {
            thick: self.thick * 3.5 * self.wisps,
            finer: self.finer * 5,
            wide_m: self.wide_m * 0.34,
            widens_m: self.widens_m * 0.27,
            lasts_s: self.lasts_s * 0.36,
            carried: 1.0 - (1.0 - self.carried) * 0.5,
            stars: self.stars / 8,
            star_m: self.star_m * 0.5,
            clear_m: self.clear_m * 0.8,
            shape: Shape::Trail,
            ..self.clone()
        }
    }

    /// What cannot be, by its name.
    /// With its plain sliders worked in: what is stepped and drawn.
    pub fn as_drawn(&self) -> Self {
        Self {
            wide_m: self.wide_m * self.cloud,
            widens_m: self.widens_m * self.cloud,
            // (A little cloud is thinner too, but a lot of it is not blacker than black.)
            thick: self.thick * self.cloud.min(1.0),
            bulges_m: (self.bulges_m * self.billows.sqrt()).min(0.6),
            edge_light: self.edge_light * self.glow,
            behind_light: (self.behind_light * self.glow).min(1.0),
            inner_light: self.inner_light * self.glow,
            room_light: self.room_light * self.glow,
            ..self.clone()
        }
    }

    pub fn check(&self) -> Result<(), String> {
        let ok = |name: &str, v: f32, (a, b): (f32, f32)| (a..=b).contains(&v).then_some(()).ok_or(format!("{name} is {v}: it can be {a} to {b}"));
        for (name, c) in [("color", self.color), ("edge_color", self.edge_color), ("star_color", self.star_color)] {
            for v in [c.0, c.1, c.2] {
                ok(name, v, (0.0, 4.0))?;
            }
        }
        ok("edge_light", self.edge_light, (0.0, 20.0))?;
        ok("behind_light", self.behind_light, (0.0, 1.0))?;
        ok("thick", self.thick, (0.1, 40.0))?;
        ok("curls", self.curls, (0.0, 2.0))?;
        ok("finer", self.finer as f32, (1.0, 6.0))?;
        ok("wisps", self.wisps, (0.0, 4.0))?;
        ok("turns", self.turns, (0.0, 3.0))?;
        ok("wide_m", self.wide_m, (0.02, 5.0))?;
        ok("widens_m", self.widens_m, (0.0, 10.0))?;
        ok("lasts_s", self.lasts_s, (0.2, 20.0))?;
        ok("streams", self.streams, (0.0, 30.0))?;
        ok("carried", self.carried, (0.0, 1.0))?;
        ok("slows_s", self.slows_s, (0.05, 10.0))?;
        ok("stars", self.stars as f32, (0.0, 20_000.0))?;
        ok("star_light", self.star_light, (0.0, 200.0))?;
        ok("star_m", self.star_m, (0.0005, 0.1))?;
        ok("clear_m", self.clear_m, (0.0, 3.0))?;
        ok("bulges_m", self.bulges_m, (0.01, 0.6))?;
        ok("flows", self.flows, (0.0, 3.0))?;
        ok("inner_light", self.inner_light, (0.0, 20.0))?;
        ok("room_light", self.room_light, (0.0, 2.0))?;
        ok("heart", self.heart, (0.0, 100.0))?;
        ok("cloud", self.cloud, (0.3, 2.5))?;
        ok("billows", self.billows, (0.4, 3.0))?;
        ok("glow", self.glow, (0.0, 5.0))?;
        ok("moves", self.moves, (0.05, 3.0))?;
        if self.steady.len() > smoke_form::STEADY {
            return Err(format!("steady: {} stars, and {} is the most", self.steady.len(), smoke_form::STEADY));
        }
        ok("most_light", self.most_light, (0.1, 1000.0))?;
        ok("own_hides", self.own_hides, (0.0, 1.0))
    }
}

/// One puff as the card is told it (`Puff` in smoke.wgsl), metres from the point that leaves them.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Puff {
    pub at: [f32; 3],
    pub r: f32,
    pub thick: f32,
    /// How much of its life is over, 0 to 1.
    pub age: f32,
    pub seed: f32,
    pub spin: f32,
}

/// A puff in its air.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Left {
    at: Vec3,
    speed: Vec3,
    /// How old it is, seconds, how old it gets, and how wide it is beside the others.
    old: f32,
    lasts: f32,
    wide: f32,
    seed: f32,
    /// How much of a wave has shoved it, 0 to 1.
    thrown: f32,
}

/// How the point that leaves the smoke moves, this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    /// The way it flies, and how fast that looks, 0 to 1.
    pub way: Vec3,
    pub pace: f32,
    pub up: Vec3,
    /// Its feet, from the point.
    pub feet: Vec3,
}

/// A spot of the skin, or of what is worn on it, that smoke comes off: metres from the point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    pub at: Vec3,
    /// Away from the body, of length 1.
    pub out: Vec3,
    /// How its limb moves, metres a second, without the flight.
    pub moves: Vec3,
    /// How much of the smoke and of the wisps comes off there, 0 to 1 each.
    pub gives: [f32; 2],
}

/// What comes off a spot of the skin for who sees with its eyes, `at` from them; `there`: how much of the ghost they see there, which is only its
/// hands and forearms. Those give off the wisps, and the rest of the body the smoke, but not right at the eyes: it would hide everything.
pub fn from_own_eyes(at: Vec3, there: f32) -> [f32; 2] {
    if there > 0.0 { [0.0, there] } else { [f32::from(u8::from(at.length() > 0.6)), 0.0] }
}

/// How surely it is somebody's own smoke to an eye that far, in the smoke's metres, from the point that leaves it: theirs in their own
/// head, everybody's from a step away.
fn is_ones_own(eye: Vec3) -> f32 {
    let s = ((eye.length() - 0.35) / 0.55).clamp(0.0, 1.0);
    1.0 - s * s * (3.0 - 2.0 * s)
}

/// How high the chest of the plain body is over its soles, metres.
pub const CHEST_M: f32 = 1.25;

/// A PLAIN BODY, for whoever smokes without one the game knows: its feet and its skin from its chest. It stands, or lies along its way
/// with its arms ahead, by its pace.
pub fn plain_body(way: Vec3, up: Vec3, pace: f32) -> (Vec3, Vec<Skin>) {
    let side = way.cross(up).normalize_or(up.any_orthonormal_vector());
    let ahead = up.cross(side);
    let turn = Quat::from_axis_angle(side, -way.angle_between(up) * 0.8 * pace.clamp(0.0, 1.0));
    let place = |v: Vec3| turn * (ahead * v.x + up * v.y + side * v.z);
    let v = Vec3::new;
    let (elbow, wrist) = (v(0.0, -0.12, 0.25).lerp(v(0.14, 0.50, 0.25), pace), v(0.08, -0.38, 0.27).lerp(v(0.12, 0.82, 0.20), pace));
    // Ahead, up and to its side: from where to where a limb goes, and how thick it is. The other half is the mirror of this one.
    let limbs = [
        (v(0.0, 0.40, 0.0), v(0.02, 0.56, 0.0), 0.095),
        (v(0.0, 0.17, 0.0), v(0.0, -0.40, 0.0), 0.135),
        (v(0.0, 0.17, 0.0), v(0.0, 0.16, 0.19), 0.06),
        (v(0.0, 0.16, 0.19), elbow, 0.042),
        (elbow, wrist, 0.034),
        (v(0.0, -0.36, 0.09), v(0.03, -0.80, 0.11), 0.068),
        (v(0.03, -0.80, 0.11), v(-0.03, -1.2, 0.11), 0.045),
    ];
    const SPOTS: usize = 300;
    let all: f32 = limbs.iter().map(|(a, b, r)| a.distance(*b) * r).sum();
    let mut before = 0.0;
    let mut skin = Vec::with_capacity(SPOTS);
    for (a, b, r) in limbs {
        let share = a.distance(b) * r / all;
        let (from, to) = (before, before + share);
        before = to;
        let (one, two) = (b - a).normalize().any_orthonormal_pair();
        for i in (from * SPOTS as f32).ceil() as usize..(to * SPOTS as f32).ceil() as usize {
            let along = (i as f32 / SPOTS as f32 - from) / share;
            // The golden angle: evenly round it.
            let (s, c) = (i as f32 * 2.399_963).sin_cos();
            let out = one * c + two * s;
            let mirror = v(1.0, 1.0, if i % 2 == 0 { 1.0 } else { -1.0 });
            skin.push(Skin { at: place((a.lerp(b, along) + out * r) * mirror), out: place(out * mirror), moves: Vec3::ZERO, gives: [1.0; 2] });
        }
    }
    (place(v(0.0, -CHEST_M, 0.0)), skin)
}

/// A shell that grows: a wave of pressure, one number from 0 to 1 for any place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wave {
    pub from: Vec3,
    /// How far its edge has come, metres.
    pub edge_m: f32,
    /// How wide it fades ahead of its edge and behind it.
    pub ahead_m: f32,
    pub behind_m: f32,
    pub strong: f32,
    pub ripples: u32,
    /// The light that comes with it, on what lies behind its edge.
    pub light: Vec3,
}

/// A wave as an effect's file has it (`Layer::Wave`).
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WaveLook {
    pub at_s: f32,
    pub for_s: f32,
    pub from: (f32, f32, f32),
    /// How far its edge comes, metres, and how much of that through its time.
    pub reach_m: f32,
    pub grow: Vec<f32>,
    pub ahead_m: f32,
    pub behind_m: f32,
    pub strong: f32,
    pub ripples: u32,
    pub color: (f32, f32, f32),
    pub light: f32,
}

impl Default for WaveLook {
    fn default() -> Self {
        Self {
            at_s: 0.0,
            for_s: 2.0,
            from: (0.0, 0.0, 0.0),
            reach_m: 7.0,
            grow: vec![0.0, 0.34, 0.6, 0.78, 0.9, 1.0],
            ahead_m: 0.3,
            behind_m: 2.5,
            strong: 1.0,
            ripples: 2,
            color: (1.0, 1.0, 1.0),
            light: 0.0,
        }
    }
}

impl WaveLook {
    /// The wave itself: from where, how much of its way it has come, how strong it is and how big the effect is played.
    pub fn now(&self, from: Vec3, grown: f32, strong: f32, size: f32) -> Wave {
        Wave {
            from,
            edge_m: self.reach_m * grown * size,
            ahead_m: self.ahead_m * size,
            behind_m: self.behind_m * size,
            strong: self.strong * strong,
            ripples: self.ripples,
            light: Vec3::from(self.color) * (self.light * strong),
        }
    }
}

impl Wave {
    fn shell(&self, off: f32) -> f32 {
        let x = if off > 0.0 { off / self.ahead_m.max(1.0e-3) } else { -off / self.behind_m.max(1.0e-3) };
        let k = (1.0 - x).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// How strongly it is at `p`: 1 on its edge.
    pub fn at(&self, p: Vec3) -> f32 {
        if self.strong <= 0.0 || self.edge_m < 0.001 {
            return 0.0;
        }
        let off = p.distance(self.from) - self.edge_m;
        let mut soft = 0.35;
        let mut w = self.shell(off);
        for i in 1..=self.ripples {
            w = w.max(soft * self.shell(off + i as f32 * 1.6 * (self.ahead_m + self.behind_m * 0.5)));
            soft *= 0.45;
        }
        w
    }
}

/// The smoke that came off one body's skin, or the thin wisps that did.
#[derive(Debug, Clone, Default)]
pub struct Trail {
    pub wisps: bool,
    /// The body or the ball that is all smoke, if it has one.
    pub form: Form,
    left: Vec<Left>,
    /// How far the point has come through its air, metres, round and round the noise's period.
    air: Vec3,
    /// How that air has turned round one who stands, and how much it lies there: 0 streams behind, 1 is a low cloud round the feet.
    spun: Quat,
    lies: f32,
    /// What is up, and how high its feet are that way.
    up: Vec3,
    floor: f32,
    due: f32,
    seq: u32,
    t: f32,
}

/// A number from 0 to 1 by two whole ones.
pub(super) fn die(n: u32, k: u32) -> f32 {
    let mut h = n.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// How far over the knees a height over the soles is, metres: 0 under them, 1 a hand's breadth higher.
fn over_the_knees(height: f32) -> f32 {
    let t = ((height - 0.38) / 0.27).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn ball(n: u32) -> Vec3 {
    let (up, turn) = (die(n, 11) * 2.0 - 1.0, die(n, 12) * std::f32::consts::TAU);
    let flat = (1.0 - up * up).sqrt();
    Vec3::new(turn.cos() * flat, up, turn.sin() * flat) * die(n, 13).cbrt()
}

impl Trail {
    /// So many seconds on. With `leaves` false it leaves no more, and what is there goes.
    pub fn step(&mut self, dt: f32, look: &SmokeLook, flight: &Flight, skin: &[Skin], wave: Option<&Wave>, leaves: bool) {
        // Never in steps so large that a puff jumps.
        let steps = (dt / 0.02).ceil().clamp(1.0, 50.0);
        for _ in 0..steps as usize {
            self.small_step(dt / steps, look, flight, skin, wave, leaves && look.shape != Shape::Inside);
        }
        if look.shape != Shape::Trail {
            self.form.step(dt, look, flight, skin, leaves);
        }
    }

    fn small_step(&mut self, dt: f32, look: &SmokeLook, flight: &Flight, skin: &[Skin], wave: Option<&Wave>, leaves: bool) {
        self.t += dt;
        (self.up, self.floor) = (flight.up, flight.feet.dot(flight.up));
        let pace = flight.pace.clamp(0.0, 1.0);
        let goes = flight.way * (pace * look.streams);
        self.air = (self.air + self.spun * goes * dt).map(|v| v.rem_euclid(PERIOD_M));
        // (A ball hangs in the air: nothing of it runs down to any feet.)
        let still = if matches!(look.shape, Shape::Star | Shape::Inside) { 0.0 } else { (1.0 - pace * 2.5).clamp(0.0, 1.0) };
        // The billows go round with the puffs, but not before those have caught up.
        self.lies += (still - self.lies) * (dt / 1.2).min(1.0);
        self.spun = (self.spun * Quat::from_axis_angle(flight.up, -TURNS * look.turns * self.lies * dt)).normalize();
        for p in &mut self.left {
            // In its own air it comes to rest; where the point stands it turns round it and sinks.
            let from_axis = p.at - flight.up * p.at.dot(flight.up);
            let away = from_axis.length().max(0.05);
            let out = from_axis / away;
            let round = flight.up.cross(out) * (TURNS * look.turns * away.min(1.0 / away));
            let height = p.at.dot(flight.up) - self.floor;
            // Each has its own place in what lies there, a low round cloud up to the knees. What comes off higher up runs down the body first.
            let runs = over_the_knees(height);
            let sinks = flight.up * -((1.6 + 1.2 * runs) * (height - 0.06 - 0.28 * p.seed)).clamp(-0.3, 0.9 + 0.9 * runs);
            let gathers = out * (0.15 + 0.75 * (p.seed * 7.3).fract().sqrt() * (1.0 - runs) - away).clamp(-0.8, 0.4) * 0.6;
            // What a wave has thrown does not come together again: the cloud stays torn open.
            let wants = ((round + gathers) * (1.0 - p.thrown) + sinks * (1.0 - 0.7 * p.thrown)) * still;
            p.speed += (wants - p.speed) * (dt / look.slows_s).min(1.0);
            if let Some(w) = wave {
                // It is shoved, hesitates, and is drawn back a little behind the edge.
                // On the floor it is swept along it, not into it.
                let out = (p.at - w.from).normalize_or(flight.up);
                let down = out.dot(flight.up).min(0.0) * self.lies * (1.0 - height / 0.5).clamp(0.0, 1.0);
                let out = (out - flight.up * down).normalize_or(out);
                p.thrown = p.thrown.max((w.at(p.at) * w.strong).min(1.0));
                let past = w.edge_m - p.at.distance(w.from);
                let back = if past > 0.35 * w.behind_m { -0.25 } else { 1.0 };
                p.speed += out * (w.at(p.at) * w.strong * 14.0 * back * dt);
            }
            p.at += (p.speed - goes) * dt;
            // It lies on what they stand on.
            let under = 0.03 + self.floor - p.at.dot(flight.up);
            if under > 0.0 && self.lies > 0.5 {
                p.at += flight.up * under;
                p.speed -= flight.up * p.speed.dot(flight.up).min(0.0);
            }
            p.old += dt;
        }
        self.left.retain(|p| p.old < p.lasts);
        if !leaves || skin.is_empty() {
            return;
        }
        // As many as fill their lives: the shader's list is never too short.
        let every = look.lasts_s * 1.05 / PUFFS as f32;
        self.due += dt;
        while self.due > every {
            self.due -= every;
            self.seq = self.seq.wrapping_add(1);
            let n = self.seq;
            // Any spot of the skin, by how much comes off there.
            let kind = usize::from(self.wisps);
            let spot = (0..12).map(|k| (&skin[(die(n, 20 + k) * skin.len() as f32) as usize % skin.len()], die(n, 40 + k))).find(|(s, luck)| *luck < s.gives[kind]);
            let Some((spot, _)) = spot else { continue };
            let (off, wide, lasts) = if self.wisps { (0.01, 0.6 + 0.8 * die(n, 3), 0.5 + 0.5 * die(n, 2)) } else { (0.05, 0.65 + 0.7 * die(n, 3), 0.75 + 0.25 * die(n, 2)) };
            let at = spot.at + spot.out * off;
            let speed = goes * look.carried + spot.out * (0.25 - 0.15 * still) + spot.moves * 0.5 + ball(n ^ 0x5555) * (0.10 + 0.35 * pace) * if self.wisps { 0.35 } else { 1.0 };
            self.left.push(Left { at, speed, old: 0.0, lasts: look.lasts_s * lasts, wide, seed: die(n, 4), thrown: 0.0 });
            if self.left.len() > PUFFS {
                self.left.remove(0);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.left.is_empty() && self.form.there <= 0.0
    }

    pub fn of_wisps() -> Self {
        Self { wisps: true, ..Default::default() }
    }

    /// Where most of it is, from the point.
    pub fn middle(&self) -> Vec3 {
        self.left.iter().map(|p| p.at).sum::<Vec3>() / self.left.len().max(1) as f32
    }

    /// Its puffs as the card is told them.
    pub fn puffs(&self, look: &SmokeLook) -> Vec<Puff> {
        self.left.iter().map(|p| {
            let age = (p.old / p.lasts).clamp(0.0, 1.0);
            // Where somebody stands it runs down their body in thin veils, to what lies round their feet.
            let veil = self.lies * over_the_knees(p.at.dot(self.up) - self.floor);
            let fades = (age / 0.03).min(1.0) * (1.0 - age * age * age) * (1.0 - 0.72 * veil);
            Puff { at: p.at.to_array(), // Thin where it leaves, and wider the longer it is out.
                r: (look.wide_m * (0.38 + 0.62 * (age * 5.0).min(1.0)) + look.widens_m * age.sqrt()) * p.wide * (1.0 - 0.6 * veil), thick: 0.92 * fades, age, seed: p.seed, spin: 1.5 + 2.0 * p.seed }
        }).collect()
    }

    /// The box round them, its long side back along `way`, so that it begins where they leave: a corner and its three sides.
    fn hull(&self, puffs: &[Puff], look: &SmokeLook, way: Vec3, up: Vec3, pushed: f32) -> (Vec3, [Vec3; 3]) {
        let x = -way.normalize_or(Vec3::X);
        let z = x.cross(up).normalize_or(x.any_orthonormal_vector());
        let y = z.cross(x);
        // Curls carry the smoke past its puffs, and a wave shoves it and rolls it up (cs_thick).
        let past = (0.45 * look.curls * (1.0 + 1.5 * pushed) + 0.1) / look.finer as f32 + 0.35 * pushed;
        let axes = [x, y, z];
        let ends = axes.map(|a| {
            let ends = puffs.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                let at = Vec3::from(p.at).dot(a);
                (lo.min(at - p.r - past), hi.max(at + p.r + past))
            });
            self.form.reaches(look).map_or(ends, |(by, all)| all.fold(ends, |(lo, hi), at| (lo.min(at.dot(a) - by), hi.max(at.dot(a) + by))))
        });
        let corner = axes[0] * ends[0].0 + axes[1] * ends[1].0 + axes[2] * ends[2].0;
        (corner, std::array::from_fn(|k| axes[k] * (ends[k].1 - ends[k].0)))
    }
}

/// The light the smoke stands in, and the eye that sees it. Places are metres from the point that leaves the smoke.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub view_proj: Mat4,
    pub eye: Vec3,
    /// The middle of the picture at 1 m, and half its width and height there.
    pub ahead: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub near_m: f32,
    /// The picture's dots.
    pub size: (u32, u32),
    /// The strongest light: toward it, and what it sends.
    pub key_way: Vec3,
    pub key: Vec3,
    pub lamp_at: Vec3,
    pub lamp: Vec3,
    /// The light from everywhere.
    pub around: Vec3,
}

/// However much more light than `most_light` there is, it is at most this share of that brighter.
const BEYOND: f32 = 0.25;

impl Seen {
    /// The same with the light on a smoke held back where it would burn out. In black space the eyes open wide for the dark, and the Sun on
    /// the smoke was then many times what it is by day: dark violet turned to glaring pink, and hid the ghost in it (2027-01-01). All
    /// its lights are held back alike, so that its shape and its colors stay; what it sends by itself is not in them.
    fn held(mut self, middle: Vec3, most: f32) -> Self {
        let lamp = self.lamp / (self.lamp_at - middle).length_squared().max(0.02);
        let gets = self.key.max_element().max(lamp.max_element()).max(self.around.max_element());
        if gets > most {
            let keeps = most * (1.0 + BEYOND * (1.0 - most / gets)) / gets;
            (self.key, self.lamp, self.around) = (self.key * keeps, self.lamp * keeps, self.around * keeps);
        }
        self
    }

    /// Toward the light from behind the smoke and below it, as the eye sees it, and what it sends: `share` of the strongest one.
    fn from_behind(&self, middle: Vec3, share: f32) -> (Vec3, Vec3) {
        let to_lamp = self.lamp_at - middle;
        let lamp = self.lamp / to_lamp.length_squared().max(0.02);
        let from = if self.key.element_sum() >= lamp.element_sum() { self.key_way } else { to_lamp };
        let away = (middle - self.eye).normalize_or(self.ahead);
        ((away * 0.7 - from.normalize_or(Vec3::Y)).normalize_or(away), Vec3::new(0.80, 0.76, 1.0) * (self.key + lamp).max_element() * share)
    }
}

/// `Smoke` in smoke.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Told {
    view_proj: [f32; 16],
    rest: [[f32; 4]; 26 + 19],
}

/// The noise the smoke is cut from, a tile that comes again: a flow without sources (red, green, blue: the curl of three smooth
/// noises), and billows (alpha: 1 in the middle of a lump). Made once, on the first smoke's first frame.
fn noise() -> Vec<u8> {
    use super::cloud_noise::{perlin3, worley3};
    let n = NOISE as i32;
    let each = |f: &(dyn Fn([f32; 3]) -> [f32; 4] + Sync)| -> Vec<[f32; 4]> {
        let mut all = vec![[0.0; 4]; (n * n * n) as usize];
        let sheet = (n * n) as usize;
        let threads = std::thread::available_parallelism().map_or(4, |c| c.get().saturating_sub(1)).clamp(1, 8);
        let part = (n as usize).div_ceil(threads) * sheet;
        std::thread::scope(|s| {
            for (k, part_of) in all.chunks_mut(part).enumerate() {
                s.spawn(move || {
                    for (i, v) in part_of.iter_mut().enumerate() {
                        let i = k * part + i;
                        let (x, y, z) = (i % n as usize, i / n as usize % n as usize, i / sheet);
                        *v = f([x, y, z].map(|c| (c as f32 + 0.5) / n as f32));
                    }
                });
            }
        });
        all
    };
    let smooth = each(&|p| {
        let two = |seed: u32| perlin3(p, 3, seed) * 0.7 + perlin3(p, 6, seed + 7) * 0.3;
        let lumps = (1.0 - worley3(p, 4, 3)) * 0.55 + (1.0 - worley3(p, 9, 5)) * 0.30 + (1.0 - worley3(p, 18, 9)) * 0.15;
        [two(21), two(42), two(63), lumps]
    });
    let at = |x: i32, y: i32, z: i32, c: usize| smooth[(z.rem_euclid(n) * n * n + y.rem_euclid(n) * n + x.rem_euclid(n)) as usize][c];
    let mut flow: Vec<[f32; 3]> = Vec::with_capacity(smooth.len());
    let mut most = 0.0f32;
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let dx = |c| at(x + 1, y, z, c) - at(x - 1, y, z, c);
                let dy = |c| at(x, y + 1, z, c) - at(x, y - 1, z, c);
                let dz = |c| at(x, y, z + 1, c) - at(x, y, z - 1, c);
                let v = [dy(2) - dz(1), dz(0) - dx(2), dx(1) - dy(0)];
                most = v.iter().fold(most, |m, c| m.max(c.abs()));
                flow.push(v);
            }
        }
    }
    let (low, high) = smooth.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v[3]), b.max(v[3])));
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    // The strongest turns are rare: half as strong as the strongest is full.
    flow.iter().zip(&smooth).flat_map(|(v, s)| [byte(0.5 + v[0] / most), byte(0.5 + v[1] / most), byte(0.5 + v[2] / most), byte((s[3] - low) / (high - low))]).collect()
}

fn volume_of(device: &wgpu::Device, label: &str, [w, h, d]: [u32; 3], format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: d },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format,
        usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

/// One smoke of a picture.
#[derive(Debug, Clone)]
pub struct Smoke {
    pub trail: Trail,
    pub look: SmokeLook,
    pub flight: Flight,
    /// Told, as all of it is, in its own metres.
    pub wave: Option<Wave>,
    /// Where the point is that leaves it, how its own axes lie there, how big it is played, and how far from the eye.
    pub at: Vec3,
    pub turn: Quat,
    pub size: f32,
    pub away: f32,
}

impl Smoke {
    /// The eye and the light in the smoke's own metres. `sun`: toward the Sun or the Moon, its color and its power; `round`: what
    /// comes from everywhere, as a plain wall gives it back. Nothing for a picture without a point it is seen from.
    pub fn seen(&self, camera: &Camera, size: (u32, u32), (toward, sun, power): ([f32; 3], [f32; 3], f32), round: Vec3, lamps: &[RoomLight]) -> Option<Seen> {
        const PI: f32 = std::f32::consts::PI;
        let (proj, view) = (camera.projection_matrix(), camera.view_matrix());
        if proj.w_axis.w != 0.0 {
            return None;
        }
        let back = self.turn.inverse();
        let mine = |v: Vec3| back * (v - self.at) / self.size;
        // Through a dot of the picture, 1 m deep.
        let (undo, turned) = (proj.inverse(), Mat3::from_mat4(view).transpose());
        let ray = |x: f32, y: f32| {
            let v = undo.project_point3(Vec3::new(x, y, 1.0));
            back * (turned * (v / -v.z))
        };
        let ahead = ray(0.0, 0.0);
        // The lamp that gives it most is one it has a bright side toward; the others are light from all round.
        let middle = self.at + self.turn * self.trail.middle() * self.size;
        let gives = |l: &RoomLight| Vec3::from(light_at(middle, std::slice::from_ref(l), [0.0; 3]));
        let best = lamps.iter().map(|l| (gives(l), l)).max_by(|a, b| a.0.element_sum().total_cmp(&b.0.element_sum())).filter(|(g, _)| g.max_element() > 0.0);
        let all = Vec3::from(light_at(middle, lamps, [0.0; 3]));
        let (lamp_at, lamp, rest) = best.map_or((Vec3::Y, Vec3::ZERO, all), |(g, l)| {
            let at = shines_from(l, middle);
            (mine(at), g * PI * (at.distance_squared(middle) / (self.size * self.size)).max(0.02), all - g)
        });
        let by = camera.exposure;
        Some(Seen {
            view_proj: proj * view * Mat4::from_scale_rotation_translation(Vec3::splat(self.size), self.turn, self.at),
            eye: mine(camera.drawn_from()),
            ahead,
            right: ray(1.0, 0.0) - ahead,
            up: ray(0.0, 1.0) - ahead,
            near_m: proj.w_axis.z / self.size,
            size,
            key_way: back * Vec3::from(toward).normalize_or(Vec3::Y),
            key: Vec3::from(sun) * power * by,
            lamp_at,
            lamp: lamp * by,
            around: (round + rest) * PI * by,
        })
    }
}

/// The room on the card that one smoke is drawn from.
struct Room {
    told: wgpu::Buffer,
    puffs: wgpu::Buffer,
    form: wgpu::Texture,
    form_rows: wgpu::Buffer,
    spots: wgpu::Buffer,
    seen: wgpu::BindGroup,
    thick: wgpu::TextureView,
    light: wgpu::TextureView,
    thick_group: wgpu::BindGroup,
    light_group: wgpu::BindGroup,
}

/// What draws smokes.
pub struct SmokePass {
    /// One for each smoke there was in the fullest picture so far.
    rooms: Vec<Room>,
    noise: wgpu::TextureView,
    again: wgpu::Sampler,
    smooth: wgpu::Sampler,
    smoke_layout: wgpu::BindGroupLayout,
    smoke_thick_layout: wgpu::BindGroupLayout,
    smoke_light_layout: wgpu::BindGroupLayout,
    smoke_over_layout: wgpu::BindGroupLayout,
    cs_thick: wgpu::ComputePipeline,
    cs_light: wgpu::ComputePipeline,
    /// Its rays, one for every second pixel each way, and what brings those up to the picture's size.
    rays: wgpu::RenderPipeline,
    up: HalfUp,
    stars: wgpu::RenderPipeline,
}

impl SmokePass {
    /// `format`: the picture's.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self::of(device, queue, format, SHADER)
    }

    fn of(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, shader: &str) -> Self {
        use wgpu::{BindingType as B, ShaderStages as S};
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Smoke"),
            source: wgpu::ShaderSource::Wgsl(shader.into()),
        });
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let volume = B::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D3, multisampled: false };
        let written = B::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: wgpu::TextureFormat::Rgba16Float, view_dimension: wgpu::TextureViewDimension::D3 };
        let depth = B::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
        let all = S::COMPUTE | S::VERTEX_FRAGMENT;
        let smoke_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("Smoke"), entries: &[
            entry(0, all, B::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
            entry(1, all, B::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None }),
            entry(2, all, volume),
            entry(3, all, B::Sampler(wgpu::SamplerBindingType::Filtering)),
            entry(4, all, B::Sampler(wgpu::SamplerBindingType::Filtering)),
            entry(5, all, volume),
            entry(6, all, B::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None }),
        ] });
        let smoke_thick_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("Smoke, how thick"), entries: &[entry(0, S::COMPUTE, written)] });
        let smoke_light_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("Smoke, what light gets there"), entries: &[entry(1, S::COMPUTE, volume), entry(2, S::COMPUTE, written)] });
        let smoke_over_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("Smoke, over the picture"), entries: &[entry(1, S::VERTEX_FRAGMENT, volume), entry(3, S::VERTEX_FRAGMENT, volume), entry(4, S::FRAGMENT, depth)] });
        let pipe_layout = |second: &wgpu::BindGroupLayout| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Smoke"), bind_group_layouts: &[Some(&smoke_layout), Some(second)], immediate_size: 0 })
        };
        let compute = |entry: &'static str, second: &wgpu::BindGroupLayout| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(entry), layout: Some(&pipe_layout(second)), module: &module, entry_point: Some(entry), compilation_options: Default::default(), cache: None })
        };
        // `fs_smoke` draws into the half picture and leaves there also what it hides; the picture itself has no use for that number.
        let render = |vs: &'static str, fs: &'static str, second: &wgpu::BindGroupLayout, format, topology, dst_factor| {
            let part = |dst_factor| wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor, operation: wgpu::BlendOperation::Add };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&pipe_layout(second)),
                vertex: wgpu::VertexState { module: &module, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState { color: part(dst_factor), alpha: part(wgpu::BlendFactor::One) }), write_mask: if fs == "fs_smoke" { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::COLOR } })],
                }),
                primitive: wgpu::PrimitiveState { topology, ..Default::default() },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let noise_tex = volume_of(device, "Smoke, noise", [NOISE; 3], wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureUsages::COPY_DST);
        queue.write_texture(noise_tex.as_image_copy(), &noise(), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(NOISE * 4), rows_per_image: Some(NOISE) }, noise_tex.size());
        let sampler = |label, how| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some(label),
                address_mode_u: how,
                address_mode_v: how,
                address_mode_w: how,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            })
        };
        let (again, smooth) = (sampler("Smoke, noise", wgpu::AddressMode::Repeat), sampler("Smoke, cells", wgpu::AddressMode::ClampToEdge));
        Self {
            cs_thick: compute("cs_thick", &smoke_thick_layout),
            cs_light: compute("cs_light", &smoke_light_layout),
            rays: render("vs_over", "fs_smoke", &smoke_over_layout, half_up::FORMAT, wgpu::PrimitiveTopology::TriangleList, wgpu::BlendFactor::Zero),
            up: HalfUp::new(device, format, true),
            stars: render("vs_star", "fs_star", &smoke_over_layout, format, wgpu::PrimitiveTopology::TriangleStrip, wgpu::BlendFactor::One),
            rooms: Vec::new(),
            noise: noise_tex.create_view(&Default::default()),
            again,
            smooth,
            smoke_layout,
            smoke_thick_layout,
            smoke_light_layout,
            smoke_over_layout,
        }
    }

    fn room(&self, device: &wgpu::Device) -> Room {
        let float = wgpu::TextureFormat::Rgba16Float;
        let thick = volume_of(device, "Smoke, how thick", CELLS, float, wgpu::TextureUsages::STORAGE_BINDING).create_view(&Default::default());
        let light = volume_of(device, "Smoke, light", CELLS.map(|c| c / LIGHT_CELL), float, wgpu::TextureUsages::STORAGE_BINDING).create_view(&Default::default());
        let buffer = |label, size: usize, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let told = buffer("Smoke", std::mem::size_of::<Told>(), wgpu::BufferUsages::UNIFORM);
        let puffs = buffer("Smoke, puffs", PUFFS * std::mem::size_of::<Puff>(), wgpu::BufferUsages::STORAGE);
        let form = volume_of(device, "Smoke, its shape", [smoke_form::CELLS as u32; 3], wgpu::TextureFormat::R8Unorm, wgpu::TextureUsages::COPY_DST);
        let spots = buffer("Smoke, its streams and points", (smoke_form::STREAMS * smoke_form::NODES + smoke_form::STEADY + smoke_form::POINTS) * 2 * 16, wgpu::BufferUsages::STORAGE);
        let form_rows = buffer("Smoke, its shape's rows", smoke_form::CELLS.pow(3), wgpu::BufferUsages::COPY_SRC);
        let form_view = form.create_view(&Default::default());
        let seen = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Smoke"),
            layout: &self.smoke_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: puffs.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&self.noise) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&self.again) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&self.smooth) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&form_view) },
                wgpu::BindGroupEntry { binding: 6, resource: spots.as_entire_binding() },
            ],
        });
        let thick_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Smoke, how thick"),
            layout: &self.smoke_thick_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&thick) }],
        });
        let light_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Smoke, light"),
            layout: &self.smoke_light_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&thick) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&light) },
            ],
        });
        Room { told, puffs, form, form_rows, spots, seen, thick, light, thick_group, light_group }
    }

    /// Have room for so many.
    pub fn rooms(&mut self, device: &wgpu::Device, many: usize) {
        while self.rooms.len() < many {
            self.rooms.push(self.room(device));
        }
    }

    /// Draw the `k`th smoke of this picture over `color`, the farthest first, before what stands nearer in `depth` (reversed, endless:
    /// how near the picture begins by how far it is). A smoke of nothing is not drawn. `timers`: of its cells, and of its picture.
    #[allow(clippy::too_many_arguments)]
    pub fn one(&self, device: &wgpu::Device, queue: &impl super::hand_in::TakesWork, enc: &mut wgpu::CommandEncoder, color: &wgpu::TextureView, depth: &wgpu::TextureView, smoke: &Smoke, seen: &Seen, k: usize, mut timers: (Option<wgpu::ComputePassTimestampWrites>, Option<wgpu::RenderPassTimestampWrites>)) {
        let (Smoke { trail, look, flight, wave, .. }, room) = (smoke, &self.rooms[k]);
        let puffs = trail.puffs(look);
        let shaped = look.shape != Shape::Trail && trail.form.reaches(look).is_some();
        if puffs.is_empty() && !shaped || look.thick <= 0.0 {
            return;
        }
        // (Of a body the ball's place says how much further out its skin is.)
        let (mut form_at, mut ball) = ([0.0, 0.0, 0.0, 1.0], ([0.0, 0.0, 0.0, smoke_form::grown_m(look)], 1.0));
        if shaped {
            if let Some((at, wide, longer)) = trail.form.ball() {
                ball = (at.extend(wide).to_array(), longer);
                form_at = trail.form.up.extend(1.0).to_array();
            } else {
                let (corner, side, cells) = trail.form.cells();
                form_at = corner.extend(side).to_array();
                // A row of a copy is 256 bytes, one of the cells 64: four quarters of the cube lie side by side.
                const N: usize = smoke_form::CELLS;
                let mut laid = vec![0u8; N * N * N];
                for (row, cells) in cells.chunks_exact(N).enumerate() {
                    let (z, y) = (row / N, row % N);
                    let at = (z % (N / 4) * N + y) * 256 + z / (N / 4) * N;
                    laid[at..at + N].copy_from_slice(cells);
                }
                queue.write_buffer(&room.form_rows, 0, &laid);
                let quarter = N as u32 / 4;
                for k in 0..4 {
                    enc.copy_buffer_to_texture(
                        wgpu::TexelCopyBufferInfo { buffer: &room.form_rows, layout: wgpu::TexelCopyBufferLayout { offset: u64::from(k) * N as u64, bytes_per_row: Some(256), rows_per_image: Some(N as u32) } },
                        wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: 0, z: k * quarter }, ..room.form.as_image_copy() },
                        wgpu::Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: quarter },
                    );
                }
            }
            queue.write_buffer(&room.spots, 0, bytemuck::cast_slice(&trail.form.spots(look)));
        }
        let lamps = if shaped { trail.form.lamps(look) } else { Default::default() };
        let lamp = |k: usize| lamps[k].at.extend(lamps[k].bright).to_array();
        let kind = match (shaped, look.shape) { (true, Shape::Body) => 1.0, (true, Shape::Star) => 2.0, (true, Shape::Inside) => 3.0, _ => 0.0 };
        let door = trail.form.door().unwrap_or((Vec3::ZERO, Vec3::Z, (0.0, 0.0)));
        // How far the light of its stars still tells.
        let reach = if kind == 3.0 { 5.0 } else { 1.2 };
        let (corner, sides) = trail.hull(&puffs, look, flight.way, flight.up, wave.map_or(0.0, |w| w.strong));
        let side = |v: Vec3| { let l = v.length().max(1.0e-3); (v / l).extend(l).to_array() };
        let c = |c: (f32, f32, f32), by: f32, w: f32| [c.0 * by, c.1 * by, c.2 * by, w];
        let none = Wave { from: Vec3::ZERO, edge_m: 0.0, ahead_m: 1.0, behind_m: 1.0, strong: 0.0, ripples: 0, light: Vec3::ZERO };
        let w = wave.unwrap_or(none);
        let thick = look.thick * if trail.wisps { 1.0 - 0.5 * trail.lies } else { 1.0 };
        let seen = seen.held(trail.middle(), look.most_light);
        let (behind_way, behind) = seen.from_behind(trail.middle(), look.behind_light);
        let spun = Mat3::from_quat(trail.spun);
        let told = Told {
            view_proj: seen.view_proj.to_cols_array(),
            rest: [
                seen.eye.extend(seen.near_m).to_array(),
                seen.right.extend(seen.size.0 as f32).to_array(),
                seen.up.extend(seen.size.1 as f32).to_array(),
                seen.ahead.extend(trail.t).to_array(),
                corner.extend(puffs.len() as f32).to_array(),
                side(sides[0]),
                side(sides[1]),
                side(sides[2]),
                trail.air.extend(thick).to_array(),
                c(look.color, 1.0, look.curls),
                // Lying, it takes up less room: half as many are as many to the eye.
                c(look.edge_color, look.edge_light, look.stars as f32 * if shaped { 1.0 } else { 1.0 - 0.5 * trail.lies }),
                c(look.star_color, look.star_light, look.star_m),
                seen.key_way.normalize_or(Vec3::Y).extend(0.45).to_array(),
                seen.key.extend(is_ones_own(seen.eye)).to_array(),
                seen.lamp_at.extend(0.12).to_array(),
                seen.lamp.extend(look.own_hides).to_array(),
                seen.around.extend(look.clear_m).to_array(),
                w.from.extend(w.edge_m).to_array(),
                [w.ahead_m, w.behind_m, w.strong, w.ripples as f32],
                w.light.extend(look.finer as f32).to_array(),
                behind_way.extend(0.0).to_array(),
                behind.extend(0.0).to_array(),
                spun.x_axis.extend(0.0).to_array(),
                spun.y_axis.extend(0.0).to_array(),
                spun.z_axis.extend(0.0).to_array(),
                flight.up.extend(trail.lies).to_array(),
                [kind, look.bulges_m, trail.form.there, trail.form.many().max(1) as f32],
                form_at,
                trail.form.drifted.extend(trail.form.ran).to_array(),
                ball.0,
                c(look.star_color, look.inner_light, ball.1),
                std::array::from_fn(|k| lamps[k].along),
                std::array::from_fn(|k| lamps[4 + k].along),
                lamp(0), lamp(1), lamp(2), lamp(3), lamp(4), lamp(5), lamp(6), lamp(7),
                door.0.extend(door.2 .0).to_array(),
                door.1.extend(door.2 .1).to_array(),
                // (While it stands, little hangs round a shape: that would hide it.)
                [reach, look.steady.len() as f32, look.heart, if kind == 2.0 { 0.3 } else { 0.45 } + trail.form.pace],
                [look.billows, 0.0, 0.0, 0.0],
            ],
        };
        queue.write_buffer(&room.told, 0, bytemuck::bytes_of(&told));
        queue.write_buffer(&room.puffs, 0, bytemuck::cast_slice(&puffs));
        let over = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Smoke, over the picture"),
            layout: &self.smoke_over_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&room.thick) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&room.light) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(depth) },
            ],
        });
        let half = self.up.half(device, seen.size);
        for (pipe, group, cells) in [(&self.cs_thick, &room.thick_group, CELLS), (&self.cs_light, &room.light_group, CELLS.map(|c| c / LIGHT_CELL))] {
            let timestamp_writes = timers.0.take();
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Smoke"), timestamp_writes });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &room.seen, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.dispatch_workgroups(cells[0].div_ceil(4), cells[1].div_ceil(4), cells[2].div_ceil(4));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Smoke, its rays"),
            timestamp_writes: timers.1.take(),
            color_attachments: &half_up::drawn_into(&half),
            ..Default::default()
        });
        pass.set_bind_group(0, &room.seen, &[]);
        pass.set_bind_group(1, &over, &[]);
        pass.set_pipeline(&self.rays);
        pass.draw(0..3, 0..1);
        drop(pass);
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Smoke"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: color, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
            ..Default::default()
        });
        self.up.up(device, &mut pass, &half, depth);
        pass.set_bind_group(0, &room.seen, &[]);
        pass.set_bind_group(1, &over, &[]);
        pass.set_pipeline(&self.stars);
        pass.draw(0..4, 0..look.stars);
    }
}

/// The pass once it is built, on a thread of its own: no frame waits for it, and the smoke is seen a moment later.
#[derive(Default)]
pub struct Smokes {
    /// While it is worked on (HUMANITY_DEV_MCP): when its shader's file was last written, and how many pictures ago that was asked.
    saved: Option<std::time::SystemTime>,
    asked: u32,
    pass: Option<SmokePass>,
    building: Option<std::sync::mpsc::Receiver<SmokePass>>,
}

impl Smokes {
    pub fn ready(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, many: usize) {
        if many == 0 {
            return;
        }
        self.saved_again(device, queue, format);
        if self.pass.is_none() {
            let (d, q) = (device.clone(), queue.clone());
            let building = self.building.get_or_insert_with(|| {
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::Builder::new().name("smoke-shaders".into()).spawn(move || _ = tx.send(SmokePass::new(&d, &q, format))).expect("a thread for the smoke's shaders");
                rx
            });
            self.pass = building.try_recv().ok();
        }
        if let Some(pass) = &mut self.pass {
            pass.rooms(device, many);
        }
    }

    /// Save smoke.wgsl while the game runs for its developer, and the smoke changes on the spot; one with a mistake is said and not taken.
    fn saved_again(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) {
        self.asked += 1;
        if self.asked % 40 != 0 || std::env::var_os("HUMANITY_DEV_MCP").is_none() {
            return;
        }
        let file = concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/smoke.wgsl");
        let Ok(when) = std::fs::metadata(file).and_then(|m| m.modified()) else { return };
        if self.saved.replace(when).is_none_or(|was| was == when) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(file) else { return };
        let fits = wgpu::naga::front::wgsl::parse_str(&text).map_err(|e| e.emit_to_string(&text)).and_then(|m| {
            wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all()).validate(&m).map(drop).map_err(|e| e.emit_to_string(&text))
        });
        match fits {
            Ok(()) => {
                self.pass = Some(SmokePass::of(device, queue, format, &text));
                log::info!("[Smoke] its shader was saved: taken");
            }
            Err(e) => log::error!("[Smoke] its shader was saved, with a mistake: {e}"),
        }
    }

    pub fn pass(&self) -> Option<&SmokePass> {
        self.pass.as_ref()
    }
}

// (The server's build has no graphics card to draw them on.)
#[cfg(all(test, feature = "native"))]
#[path = "smoke_tests.rs"]
mod tests;
