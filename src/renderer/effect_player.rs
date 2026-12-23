//! Effect files and the one player of them (2026-12-22, docs/design/visual-effects.md, block 1).
//!
//! An effect is a text file, `data/effects/<name>.ron`: LAYERS on a timeline, each one particles (a row
//! of `data/particles.ron`), a surface, a beam, a trail, a light or a sound. A campfire is flames, smoke, a warm light and a
//! crackle; an explosion is a burst, a flash of light and a bang. The game says what happened and where
//! ([`EffectPlayer::play`]); what that looks like is only ever said in the file, which is read again
//! whenever it is saved. An effect is never sent over the network: what happened is, and each computer
//! draws its own.
//!
//! TWO RULES NO FILE CAN GET ROUND (section 4 of the design):
//!
//! - AT MOST THREE FLASHES A SECOND on the whole screen. How much light a layer gives, by its strength, its size
//!   and how much of it is there, goes through [`Rise`], which asks the screen's guard (`flash_guard.rs`) before it
//!   lets the screen brighten; particles that come out together ask too. Told no, the light stays as dim as it was
//!   and the particles do not come, while the sound and the rest still do. So a curve written to strobe is simply
//!   not drawn as one. And what moves in a layer, its lines, its patches, its beads, a bolt from one way to the
//!   next, never goes past a point fast enough to make it flicker (`flash_guard.rs` `MOST_PAST`).
//! - REDUCE MOTION has a version of every effect: `still` says which, and a file without it does not
//!   load, so nobody can forget it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use glam::{Mat3, Quat, Vec3};

use super::effect_bend::{Bend, Bent};
use super::effect_shapes::{bolt, forks, Beam, Instance, Now, Paint, Pieces, Surface, Trail};
use super::flash_guard::{held, MOST_PAST};
use super::light::RoomLight;
use crate::assets::ron_edit;
use super::particles::{EmitterDef, EmitterId, Frames, ParticleSystem, Space};

/// The folder of the files, under the data folder.
pub const DIR: &str = "effects";

/// How much brighter something may grow, as a part of its full brightness, before that is a flash (the
/// tenth is WCAG 2.3.1's own).
const FLASH_STEP: f32 = 0.1;
/// Two flashes closer together than this are one to the eye: an effect's burst and its light.
const ONE_FLASH_S: f32 = 0.08;

/// One thing an effect does.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Layer {
    /// Particles: a row of `data/particles.ron`, sent out from here.
    Particles {
        effect: String,
        /// When it starts, seconds after the effect does, and how long it goes on (0 = as long as the
        /// effect does; a row that bursts bursts once).
        #[serde(default)]
        at_s: f32,
        #[serde(default)]
        for_s: f32,
        /// Where, from the effect's own place: sideways, up, along the way it points; metres.
        #[serde(default)]
        from: (f32, f32, f32),
        #[serde(default = "one")]
        amount: f32,
        #[serde(default = "one")]
        size: f32,
        #[serde(default = "one")]
        speed: f32,
        /// Multiplies its colours: grey smoke with a green one is a poisonous cloud.
        #[serde(default = "white")]
        tint: (f32, f32, f32),
    },
    /// A light, as a lamp is one: it falls on the walls, the floor and the people.
    Light {
        #[serde(default)]
        at_s: f32,
        #[serde(default)]
        for_s: f32,
        #[serde(default)]
        from: (f32, f32, f32),
        color: (f32, f32, f32),
        /// As the home's lamps are measured: a ceiling lamp is about 6.
        power: f32,
        reach_m: f32,
        /// How bright through its time (`for_s`), 0 to 1, any number of steps; left out, all the way up.
        #[serde(default)]
        strength: Vec<f32>,
        /// How much it wavers, a part of its power: a fire is 0.04. More than 0.045 is held there, so
        /// that from its brightest to its dimmest is never a flash.
        #[serde(default)]
        waver: f32,
    },
    /// A glowing surface: a shield, a hologram, a column of light, a ring on the ground.
    Surface(Surface),
    /// A beam, or a bolt of lightning.
    Beam(Beam),
    /// What it leaves behind it as it moves.
    Trail(Trail),
    /// Something that bends the picture behind it: a shockwave, hot air, a heavy thing. There is
    /// none with Reduce motion on, whatever the file says.
    Bend(Bend),
    /// A look of `data/looks.ron` on the picture of whoever stands in the effect, for a moment.
    Look {
        look: String,
        #[serde(default)]
        at_s: f32,
        #[serde(default)]
        for_s: f32,
        #[serde(default)]
        strength: Vec<f32>,
        /// How far from its middle line somebody still stands in it, metres.
        #[serde(default = "one")]
        within_m: f32,
    },
    /// A sound of `data/sounds.toml`, once.
    Sound {
        id: String,
        #[serde(default)]
        at_s: f32,
    },
}

fn one() -> f32 {
    1.0
}

fn white() -> (f32, f32, f32) {
    (1.0, 1.0, 1.0)
}

impl Layer {
    /// What it is: its kind, and what it sends out, shows or plays. Other numbers leave it what it was.
    fn kind(&self) -> (std::mem::Discriminant<Self>, &str) {
        let of = match self {
            Layer::Particles { effect, .. } => effect.as_str(),
            Layer::Look { look, .. } => look.as_str(),
            Layer::Sound { id, .. } => id.as_str(),
            _ => "",
        };
        (std::mem::discriminant(self), of)
    }

    /// The numbers its stand's panel can change, as the file writes them.
    fn numbers(&self) -> Vec<(&'static str, String)> {
        let n = |v: &f32| format!("{:?}", (v * 1000.0).round() / 1000.0);
        let three = |v: &(f32, f32, f32)| format!("({}, {}, {})", n(&v.0), n(&v.1), n(&v.2));
        match self {
            Layer::Particles { amount, size, speed, tint, .. } => vec![("amount", n(amount)), ("size", n(size)), ("speed", n(speed)), ("tint", three(tint))],
            Layer::Light { color, power, reach_m, waver, .. } => {
                vec![("color", three(color)), ("power", n(power)), ("reach_m", n(reach_m)), ("waver", n(waver))]
            }
            Layer::Surface(s) => vec![
                ("size", three(&s.size)),
                ("color", three(&s.color)),
                ("edge_color", three(&s.edge_color)),
                ("light", n(&s.light)),
                ("covers", n(&s.covers)),
                ("face", n(&s.face)),
                ("edge", n(&s.edge)),
                ("edge_width", n(&s.edge_width)),
                ("lines", n(&s.lines)),
                ("uneven", n(&s.uneven)),
            ],
            Layer::Beam(b) => vec![("width_m", n(&b.width_m)), ("color", three(&b.color)), ("light", n(&b.light)), ("jagged", n(&b.jagged)), ("forks", b.forks.to_string())],
            Layer::Trail(t) => vec![("width_m", n(&t.width_m)), ("color", three(&t.color)), ("light", n(&t.light)), ("lasts_s", n(&t.lasts_s))],
            Layer::Bend(b) => vec![("size_m", n(&b.size_m)), ("push", n(&b.push))],
            Layer::Look { .. } | Layer::Sound { .. } => Vec::new(),
        }
    }

    /// Every number a file gave it, for the check that none is absurd: where it is may be to any side.
    fn all_numbers(&self) -> Vec<f32> {
        let away = |v: &(f32, f32, f32)| [v.0.abs(), v.1.abs(), v.2.abs()];
        let three = |v: &(f32, f32, f32)| [v.0, v.1, v.2];
        match self {
            Layer::Particles { at_s, for_s, from, amount, size, speed, tint, .. } => [&away(from)[..], &three(tint), &[*at_s, *for_s, *amount, *size, *speed]].concat(),
            Layer::Light { at_s, for_s, from, color, power, reach_m, strength, waver } => [&away(from)[..], &three(color), &[*at_s, *for_s, *power, *reach_m, *waver], strength].concat(),
            Layer::Surface(s) => [
                &away(&s.from)[..],
                &three(&s.size),
                &three(&s.color),
                &three(&s.edge_color),
                &[s.at_s, s.for_s, s.rise_s, s.turns.abs(), s.light, s.covers, s.face, s.edge, s.edge_width, s.top, s.touch_m],
                &[s.flare, s.lines, s.lines_speed.abs(), s.uneven, s.uneven_m, s.uneven_speed.abs()],
                &s.grow,
                &s.strength,
                &s.gone,
            ]
            .concat(),
            Layer::Beam(b) => [&away(&b.from)[..], &away(&b.to), &three(&b.color), &[b.at_s, b.for_s, b.rise_s, b.width_m, b.light, b.covers, b.jagged, b.again_s, b.beads, b.beads_speed.abs()], &b.strength].concat(),
            Layer::Trail(t) => [&away(&t.from)[..], &three(&t.color), &[t.at_s, t.for_s, t.lasts_s, t.width_m, t.light, t.covers, t.circle_m, t.circle_s], &t.strength].concat(),
            Layer::Bend(b) => [&away(&b.from)[..], &[b.at_s, b.for_s, b.rise_s, b.size_m, b.push], &b.grow, &b.strength].concat(),
            Layer::Look { at_s, for_s, strength, within_m, .. } => [&[*at_s, *for_s, *within_m][..], strength].concat(),
            Layer::Sound { at_s, .. } => vec![*at_s],
        }
    }
}

/// What the effect is while Reduce motion is on. Every file says so.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub enum Still {
    /// Nothing in it moves fast: it stays as it is, but for what bends the picture, which goes.
    AsItIs,
    /// These layers instead.
    Instead(Vec<Layer>),
}

/// One effect file.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    /// How long it lasts, seconds; 0 goes on until whoever started it ends it.
    #[serde(default)]
    pub lasts_s: f32,
    pub layers: Vec<Layer>,
    pub still: Still,
}

impl Effect {
    /// One file's text, as it is written: a layer's own name stands before its numbers.
    pub(crate) fn from_text(text: &str) -> Result<Self, String> {
        let options = ron::Options::default().with_default_extension(ron::extensions::Extensions::UNWRAP_VARIANT_NEWTYPES);
        options.from_str(text).map_err(|e| format!("RON parse error: {e}"))
    }

    /// Read one file's text, and refuse what could not be played: a particle row or a sound there is
    /// none of is the caller's to know (`effects`, `sounds` say yes or no to a name).
    fn parse(text: &str, effects: &dyn Fn(&str) -> bool, sounds: &dyn Fn(&str) -> bool) -> Result<Self, String> {
        let e = Self::from_text(text)?;
        e.check()?;
        for l in e.layers.iter().chain(e.instead()) {
            match l {
                Layer::Particles { effect, .. } if !effects(effect) => return Err(format!("there is no {effect:?} in data/{}", super::particle_defs::FILE)),
                Layer::Sound { id, .. } if !sounds(id) => return Err(format!("there is no sound {id:?} in data/sounds.toml")),
                Layer::Look { look, .. } if !super::effect_looks::all().has(look) => return Err(format!("there is no look {look:?} in data/{}", super::effect_looks::FILE)),
                _ => {}
            }
        }
        Ok(e)
    }

    /// Whether its numbers are ones that can be played.
    fn check(&self) -> Result<(), String> {
        if !(0.0..=600.0).contains(&self.lasts_s) {
            return Err("lasts_s must be 0 to 600 seconds".into());
        }
        match self.layers.iter().chain(self.instead()).flat_map(Layer::all_numbers).find(|n| !(0.0..=1000.0).contains(n)) {
            Some(n) => Err(format!("{n} is not a number a layer can have (0 to 1000)")),
            None => Ok(()),
        }
    }

    /// The layers it has for Reduce motion; none when it stays as it is.
    fn instead(&self) -> &[Layer] {
        if let Still::Instead(l) = &self.still { l } else { &[] }
    }

    /// Whether it sends out this row of `data/particles.ron`.
    pub fn sends_out(&self, row: &str) -> bool {
        self.layers.iter().any(|l| matches!(l, Layer::Particles { effect, .. } if effect == row))
    }

    /// The layers to play.
    pub fn layers(&self, still: bool) -> &[Layer] {
        match &self.still {
            Still::Instead(l) if still => l,
            _ => &self.layers,
        }
    }

    pub fn layers_mut(&mut self, still: bool) -> &mut [Layer] {
        match &mut self.still {
            Still::Instead(l) if still => l,
            _ => &mut self.layers,
        }
    }
}

/// A layer's right to brighten the screen. It lets its light fall as it likes and asks before it lets it rise by a
/// tenth or more; until it is told yes it holds it where it was.
#[derive(Clone, Copy, Debug, Default)]
struct Rise {
    /// How much light it gives now, having asked: 1 is a white wall in a lit room.
    light: f32,
    /// The dimmest it has been since the last flash let through.
    low: f32,
    /// A flash was let through and has not begun to fall again.
    up: bool,
}

impl Rise {
    /// How strong to draw something that is to be `want` strong, of which `shown` is there (it is still small, or
    /// partly eaten away: 0 to 1), and which gives `loud` much light when all of it is. A tenth of its own light
    /// counts, or a tenth of a white wall's when it is brighter than one: of a light of a thousand, that is little.
    fn strength(&mut self, want: f32, shown: f32, loud: f32, ask: &mut dyn FnMut() -> bool) -> f32 {
        let light = want * shown * loud.max(1.0);
        self.light = self.through(light, ask);
        if self.light >= light { want } else { want * self.light / light }
    }

    fn through(&mut self, want: f32, ask: &mut dyn FnMut() -> bool) -> f32 {
        if self.up {
            // On its way up or at its top, all one flash; over once it has fallen by a tenth.
            if want <= self.low - FLASH_STEP {
                self.up = false;
            }
            self.low = if self.up { self.low.max(want) } else { want };
            return want;
        }
        self.low = self.low.min(want);
        if want < self.low + FLASH_STEP {
            return want;
        }
        if ask() {
            (self.up, self.low) = (true, want);
            return want;
        }
        self.low
    }
}

/// Names one effect being played.
pub type PlayId = u64;

/// Where an effect is played, and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: Vec3,
    /// The way it points: its layers' third number goes that way. Nothing (0, 0, 0) is no way in
    /// particular.
    pub along: Vec3,
    /// Which way is up there: on a planet's ground it is not the scene's own up.
    pub up: Vec3,
    /// Where its beams end, when that is somewhere the game knows (whom it hits) and not the file.
    pub to: Option<Vec3>,
    pub space: Space,
}

impl Place {
    /// On the home, standing up, in its own metres.
    pub fn home(at: Vec3) -> Self {
        Self { at, along: Vec3::ZERO, up: Vec3::Y, to: None, space: Space::Home }
    }

    /// In render space, with the up of the ground there.
    pub fn render(at: Vec3, up: Vec3) -> Self {
        Self { at, along: Vec3::ZERO, up, to: None, space: Space::Render }
    }

    pub fn facing(self, along: Vec3) -> Self {
        Self { along, ..self }
    }

    /// The turn that puts an effect's own sideways, up and along where they go here.
    fn turn(&self) -> Quat {
        let up = self.up.normalize_or(Vec3::Y);
        let z = self.along.normalize_or_zero();
        if z == Vec3::ZERO {
            return Quat::from_rotation_arc(Vec3::Y, up);
        }
        // Straight up or down has no sideways of its own: any will do.
        let x = up.cross(z).try_normalize().unwrap_or_else(|| z.any_orthonormal_vector());
        Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
    }
}

/// What one layer of a playing effect is doing.
#[derive(Clone, Debug, Default)]
struct Running {
    /// What layer it is of (`Layer::kind`): after a save another may stand in its place.
    kind: Option<(std::mem::Discriminant<Layer>, String)>,
    begun: bool,
    emitter: Option<EmitterId>,
    /// When it was last let flash, by the effect's own clock.
    flashed_s: Option<f32>,
    rise: Rise,
    /// How bright a light, a surface or a strip is now, as a part of its power.
    bright: f32,
    /// How big a surface is now, a part of its size, and how much of it is eaten away: kept from the moment the flash
    /// guard was asked about, or the picture would be a frame ahead of what was allowed.
    grown: f32,
    gone: f32,
    /// Where a trail has been, the oldest first, and how long ago each was.
    path: Vec<(Vec3, f32)>,
}

impl Running {
    /// A layer that begins in an effect `age` old: a sound whose moment is past is not made up for.
    fn of(l: &Layer, age: f32) -> Self {
        let (kind, of) = l.kind();
        Self { kind: Some((kind, of.to_string())), begun: matches!(l, Layer::Sound { at_s, .. } if age > *at_s), ..Default::default() }
    }

    fn is(&self, l: &Layer) -> bool {
        self.kind.as_ref().is_some_and(|(kind, of)| (*kind, of.as_str()) == l.kind())
    }
}

/// One effect being played.
struct Playing {
    id: PlayId,
    effect: String,
    place: Place,
    floor: Option<f32>,
    age_s: f32,
    /// Asked to end: nothing more begins, and the lights go out over `FADE_S`.
    ending_s: Option<f32>,
    layers: Vec<Running>,
    /// Which of its versions they are of, and the frame it was last in.
    still: bool,
    space: Space,
    /// When it was last let flash, by its own clock.
    flashed_s: f32,
    /// Where something struck it, and how long ago.
    hits: Vec<(Vec3, f32)>,
    scale: Scale,
    /// The versions of the effects and of the particle rows its emitters' own rows were made from.
    from: (u64, u64),
}

/// Keeps the `most` lamps that light the place round `eye` best (Settings, Graphics, Effects). One that is only
/// just among them is dim, and grows as it counts for more, so that none goes on or off as you walk past.
pub fn keep_lamps(lamps: &mut Vec<RoomLight>, eye: Vec3, most: usize) {
    if lamps.len() <= most {
        return;
    }
    let worth = |l: &RoomLight| l.intensity * Vec3::from(l.color).max_element() / (1.0 + l.pos.distance_squared(eye));
    lamps.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    let line = worth(&lamps[most]);
    lamps.truncate(most);
    for l in lamps {
        // Whole from half as much again as the first that is left out.
        l.intensity *= ((worth(l) / line.max(1.0e-9) - 1.0) * 2.0).clamp(0.0, 1.0);
    }
}

/// How long the lights of an effect that is ended take to go out.
const FADE_S: f32 = 0.4;

/// How much more or less of an effect to play: the rows of the effects row, a small spell and a great one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub amount: f32,
    pub size: f32,
    pub speed: f32,
    pub light: f32,
}

impl Default for Scale {
    fn default() -> Self {
        Self { amount: 1.0, size: 1.0, speed: 1.0, light: 1.0 }
    }
}

/// Everything being played, and the files.
#[derive(Default)]
pub struct EffectPlayer {
    /// Each effect as it is played, and as its file has it: they differ while one is being changed at
    /// its stand on the street, until it is saved or put back.
    live: BTreeMap<String, Effect>,
    files: BTreeMap<String, Effect>,
    playing: Vec<Playing>,
    last: PlayId,
    version: u64,
    /// Names asked for that there is no file of, each told once.
    missing: BTreeSet<String>,
}

/// A particle row as a layer plays it; None when that is the row itself.
fn own_row(def: &EmitterDef, Scale { amount, size, speed, light }: Scale, tint: (f32, f32, f32)) -> Option<EmitterDef> {
    if (amount, size, speed, light) == (1.0, 1.0, 1.0, 1.0) && tint == white() {
        return None;
    }
    Some(EmitterDef {
        spawn_rate: def.spawn_rate * amount,
        burst: (def.burst as f32 * amount).ceil() as usize,
        size: def.size.iter().map(|s| s * size).collect(),
        spawn_radius: def.spawn_radius * size,
        speed_min: def.speed_min * speed,
        speed_max: def.speed_max * speed,
        emissive: def.emissive * light,
        color: def.color.iter().map(|c| [c[0] * tint.0, c[1] * tint.1, c[2] * tint.2, c[3]]).collect(),
        ..def.clone()
    })
}

/// A curve at `t` (0 to 1), which stays between nothing and all; one with nothing in it is all the way up.
fn curve(steps: &[f32], t: f32) -> f32 {
    grown(steps, t).clamp(0.0, 1.0)
}

/// The same, which may go past 1: something's size.
fn grown(steps: &[f32], t: f32) -> f32 {
    let Some(last) = steps.len().checked_sub(1) else { return 1.0 };
    let x = t.clamp(0.0, 1.0) * last as f32;
    let i = (x as usize).min(last);
    let (a, b) = (steps[i], steps[(i + 1).min(last)]);
    a + (b - a) * x.fract()
}

/// The biggest of a colour's three.
fn most((r, g, b): (f32, f32, f32)) -> f32 {
    r.max(g).max(b)
}

/// How strong something is at `age`, by its own time in the effect: `for_s` 0 goes on, coming up over
/// `rise_s`.
fn strong(age: f32, (at_s, for_s, rise_s): (f32, f32, f32), strength: &[f32]) -> f32 {
    let t = age - at_s;
    if t < 0.0 || (for_s > 0.0 && t >= for_s) {
        return 0.0;
    }
    curve(strength, through(age, at_s, for_s)) * if rise_s > 0.0 { (t / rise_s).min(1.0) } else { 1.0 }
}

/// How far through its own time something is, 0 to 1.
fn through(age: f32, at_s: f32, for_s: f32) -> f32 {
    if for_s > 0.0 { ((age - at_s) / for_s).clamp(0.0, 1.0) } else { 0.0 }
}

/// How much of a surface is eaten away at `t`, 0 to 1.
fn gone(s: &Surface, t: f32) -> f32 {
    if s.gone.is_empty() { 0.0 } else { curve(&s.gone, t) }
}

/// How far a point is from the nearest of a line's.
fn from_line(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1.0e-9)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// How long a surface shows that something struck it.
const HIT_S: f32 = 1.5;

/// A slow uneven wave between -1 and 1: three sines that never line up.
fn waver_at(t: f32, seed: f32) -> f32 {
    ((t * 7.3 + seed).sin() + (t * 11.9 + seed * 2.1).sin() + (t * 4.1 + seed * 0.7).sin()) / 3.0
}

impl EffectPlayer {
    /// Read every file in the folder. One with a mistake is left out, or stays as it was when it had
    /// been read before; the log says which and why. The names that could not be read come back.
    pub fn read(&mut self, data_dir: &Path, effects: &dyn Fn(&str) -> bool, sounds: &dyn Fn(&str) -> bool) -> Vec<(String, String)> {
        let mut found = BTreeMap::new();
        let mut refused = Vec::new();
        let dir = std::fs::read_dir(data_dir.join(DIR)).into_iter().flatten().flatten().map(|f| f.path());
        for path in dir.filter(|p| p.extension().is_some_and(|e| e == "ron")) {
            let Some(name) = path.file_stem().and_then(|n| n.to_str()).map(str::to_string) else { continue };
            let text = if effects(&name) { Err(format!("data/{} has an effect of that name already", super::particle_defs::FILE)) } else { std::fs::read_to_string(&path).map_err(|e| e.to_string()) };
            match text.and_then(|t| Effect::parse(&t, effects, sounds)) {
                Ok(e) => {
                    found.insert(name, e);
                }
                Err(why) => {
                    log::error!("data/{DIR}/{name}.ron is not used: {why}");
                    if let Some(was) = self.files.get(&name) {
                        found.insert(name.clone(), was.clone());
                    }
                    refused.push((name, why));
                }
            }
        }
        if found != self.files {
            // What someone is changing at a stand stays changed; everything else is as the files say.
            let edited: Vec<_> = self.live.iter().filter(|(n, e)| found.contains_key(*n) && self.files.get(*n) != Some(*e)).map(|(n, e)| (n.clone(), e.clone())).collect();
            self.live = found.clone();
            self.live.extend(edited);
            self.files = found;
            self.version += 1;
        }
        refused
    }

    /// Change how an effect is played, everywhere, until `save` or `put_back`.
    pub fn set(&mut self, name: &str, effect: Effect) {
        if self.live.get(name).is_some_and(|e| *e != effect) {
            self.live.insert(name.to_string(), effect);
            self.version += 1;
        }
    }

    /// The effect as its file has it.
    pub fn file(&self, name: &str) -> Option<&Effect> {
        self.files.get(name)
    }

    /// Whether it is being changed: not what its file says.
    pub fn edited(&self, name: &str) -> bool {
        self.live.get(name) != self.files.get(name)
    }

    /// How many particles of it are in the air at a time, at the most; `still` is Reduce motion.
    pub fn at_once(&self, name: &str, scale: Scale, still: bool, particles: &ParticleSystem) -> usize {
        let layers = self.live.get(name).map_or(&[][..], |e| e.layers(still));
        let each = layers.iter().filter_map(|l| {
            let Layer::Particles { effect, for_s, amount, .. } = l else { return None };
            let def = particles.def(effect)?;
            let own = own_row(def, Scale { amount: amount * scale.amount, ..Default::default() }, white()).unwrap_or_else(|| def.clone());
            // One that comes out for less than a life never has a whole life's worth in the air.
            let brief = if *for_s > 0.0 && own.burst == 0 { (own.spawn_rate * for_s).ceil() as usize } else { usize::MAX };
            Some(own.at_once().min(brief))
        });
        each.sum()
    }

    /// Throw the changes away.
    pub fn put_back(&mut self, name: &str) {
        if let Some(e) = self.files.get(name).cloned() {
            self.set(name, e);
        }
    }

    /// Write what was changed into the effect's file: those numbers only, its notes left alone. Nothing is
    /// written when the game could not read it afterwards, or when somebody put other layers there meanwhile.
    pub fn save(&mut self, data_dir: &Path, name: &str) -> Result<(), String> {
        let (Some(live), Some(file)) = (self.live.get(name), self.files.get(name)) else { return Err(format!("there is no {name}")) };
        let path = data_dir.join(DIR).join(format!("{name}.ron"));
        let mut text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let there = Effect::from_text(&text)?;
        let same = |a: &[Layer], b: &[Layer]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.kind() == b.kind());
        // The file's two lists, each as it is played, as it was read, and as it stands in the file now.
        let lists = [("layers", &live.layers[..], &file.layers[..], &there.layers[..]), ("still", live.instead(), file.instead(), there.instead())];
        let mut wrote = Vec::new();
        for (list, now, was, there) in lists {
            if !same(now, was) || !same(now, there) {
                return Err("other layers were written into its file meanwhile. Put back, then change it again".into());
            }
            for (i, (now, was)) in now.iter().zip(was).enumerate() {
                let changed: Vec<_> = now.numbers().into_iter().zip(was.numbers()).filter(|(n, w)| n != w).map(|(n, _)| n).collect();
                if !changed.is_empty() {
                    text = ron_edit::set_list_item_fields(&text, list, i, &changed).map_err(|e| e.to_string())?;
                    wrote.push((list == "still", i, changed));
                }
            }
        }
        let saved = Effect::from_text(&text)?;
        saved.check()?;
        let reads_back = |(still, i, changed): &(bool, usize, Vec<(&'static str, String)>)| {
            let layers: &[Layer] = if *still { saved.instead() } else { &saved.layers };
            let numbers = layers[*i].numbers();
            changed.iter().all(|c| numbers.contains(c))
        };
        if !wrote.iter().all(reads_back) {
            return Err("the changes did not read back as they were written".into());
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        self.files.insert(name.to_string(), saved.clone());
        self.live.insert(name.to_string(), saved);
        self.version += 1;
        Ok(())
    }

    /// Every effect's name, in the alphabet's order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.live.keys().map(String::as_str)
    }

    pub fn get(&self, name: &str) -> Option<&Effect> {
        self.live.get(name)
    }

    /// Goes up whenever a file changed.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Play an effect at a place. None, said in the log once for each name, when there is no such
    /// effect.
    pub fn play(&mut self, name: &str, place: Place) -> Option<PlayId> {
        if !self.live.contains_key(name) {
            if self.missing.insert(name.to_string()) {
                log::warn!("[Effects] there is no data/{DIR}/{name}.ron to play");
            }
            return None;
        }
        self.last += 1;
        self.playing.push(Playing {
            id: self.last,
            effect: name.to_string(),
            place,
            floor: None,
            age_s: 0.0,
            ending_s: None,
            layers: Vec::new(),
            still: false,
            space: place.space,
            flashed_s: f32::NEG_INFINITY,
            hits: Vec::new(),
            scale: Scale::default(),
            from: (0, 0),
        });
        Some(self.last)
    }

    /// Whether it is still being played.
    pub fn is_playing(&self, id: PlayId) -> bool {
        self.playing.iter().any(|p| p.id == id)
    }

    /// Move it (a torch in a hand).
    pub fn move_to(&mut self, id: PlayId, place: Place) {
        if let Some(p) = self.playing.iter_mut().find(|p| p.id == id) {
            p.place = place;
        }
    }

    /// Play it with more or less of everything.
    pub fn scale(&mut self, id: PlayId, scale: Scale) {
        if let Some(p) = self.playing.iter_mut().find(|p| p.id == id) {
            (p.scale, p.from) = (scale, (0, 0));
        }
    }

    /// The emitters it has going, for reading what they cost.
    pub fn emitters(&self, id: PlayId) -> Vec<EmitterId> {
        self.playing.iter().filter(|p| p.id == id).flat_map(|p| &p.layers).filter_map(|l| l.emitter).collect()
    }

    /// The floor under it, for what falls and bounces: how high it is, measured along the place's up.
    pub fn stand_on(&mut self, id: PlayId, floor: f32) {
        if let Some(p) = self.playing.iter_mut().find(|p| p.id == id) {
            p.floor = Some(floor);
        }
    }

    /// Something struck it from that way (in its place's own frame): where its first surface is, there it
    /// ripples. False when it has none, or when the screen may not flash now (`ask`): then it is not seen,
    /// and its sound still is heard.
    pub fn hit(&mut self, id: PlayId, way: Vec3, still: bool, ask: &mut dyn FnMut() -> bool) -> bool {
        let Some(p) = self.playing.iter_mut().find(|p| p.id == id) else { return false };
        let layers = self.live.get(&p.effect).map_or(&[][..], |e| e.layers(still));
        let Some(s) = layers.iter().find_map(|l| if let Layer::Surface(s) = l { Some(s) } else { None }) else { return false };
        let turn = p.place.turn();
        let own = turn.inverse() * way.normalize_or(Vec3::Y);
        // From the middle out: half its size, or all of a dome's height.
        let half = Vec3::from(s.size) * if s.form == super::effect_shapes::Form::Dome { Vec3::new(0.5, 1.0, 0.5) } else { Vec3::splat(0.5) };
        if !ask() {
            return false;
        }
        if p.hits.len() == super::effect_shapes::HITS {
            p.hits.remove(0);
        }
        p.hits.push((p.place.at + turn * ((Vec3::from(s.from) + own * half) * p.scale.size), 0.0));
        true
    }

    /// End it: nothing more comes out, what is in the air lives out its time, its lights go out.
    pub fn end(&mut self, id: PlayId) {
        if let Some(p) = self.playing.iter_mut().find(|p| p.id == id) {
            p.ending_s.get_or_insert(0.0);
        }
    }

    /// Take one away at once, with nothing of it left in the air.
    pub fn remove(&mut self, id: PlayId, particles: &mut ParticleSystem) {
        for e in self.emitters(id) {
            particles.remove(e);
        }
        self.playing.retain(|p| p.id != id);
    }

    /// Take every one away at once.
    pub fn clear(&mut self, particles: &mut ParticleSystem) {
        for id in self.playing.iter().map(|p| p.id).collect::<Vec<_>>() {
            self.remove(id, particles);
        }
    }

    /// A frame moved under what is in it: it moves back by `delta` (`ParticleSystem::shift`).
    pub fn shift(&mut self, space: Space, delta: Vec3) {
        for p in self.playing.iter_mut().filter(|p| p.place.space == space) {
            p.place.at += delta;
            p.place.to = p.place.to.map(|to| to + delta);
            p.hits.iter_mut().for_each(|h| h.0 += delta);
            p.layers.iter_mut().flat_map(|l| &mut l.path).for_each(|at| at.0 += delta);
        }
    }

    /// A frame is gone, and all that played in it (`ParticleSystem::clear` takes its particles).
    pub fn leave(&mut self, space: Space) {
        self.playing.retain(|p| p.place.space != space);
    }

    /// Let `dt` seconds pass. `still` is Reduce motion; `ask` is the screen's flash guard. The sounds
    /// that begin now come back: whose, which and where.
    pub fn step(&mut self, dt: f32, still: bool, particles: &mut ParticleSystem, ask: &mut dyn FnMut() -> bool) -> Vec<(PlayId, String, Place)> {
        let mut sounds = Vec::new();
        for p in &mut self.playing {
            let Some(effect) = self.live.get(&p.effect) else {
                // Its file is gone: it goes out like one that was ended.
                *p.ending_s.get_or_insert(0.0) += dt;
                continue;
            };
            let layers = effect.layers(still);
            let from = (self.version, particles.defs.version());
            let changed = std::mem::replace(&mut p.from, from) != from;
            let flipped = std::mem::replace(&mut p.still, still) != still;
            if p.layers.len() != layers.len() || flipped {
                // It begins, or its file or Reduce motion changed under it: from its first layer again.
                for e in p.layers.drain(..).filter_map(|l| l.emitter) {
                    particles.end(e);
                }
                p.layers = layers.iter().map(|l| Running::of(l, p.age_s)).collect();
            } else if changed {
                // Another layer where one was begins from its own beginning; the others go on.
                for (l, run) in layers.iter().zip(&mut p.layers).filter(|(l, run)| !run.is(l)) {
                    if let Some(e) = run.emitter {
                        particles.end(e);
                    }
                    *run = Running::of(l, p.age_s);
                }
            }
            if std::mem::replace(&mut p.space, p.place.space) != p.place.space {
                // It went with somebody from the home to the ground, or back. What is in the air stays behind, and
                // where a trail was and where something struck are places of the frame it left.
                p.hits.clear();
                for run in &mut p.layers {
                    run.path.clear();
                    if let Some(e) = run.emitter.take() {
                        run.begun = !particles.get_mut(e).is_some_and(|e| e.streams);
                        particles.end(e);
                    }
                }
            }
            let (age, place, turn, flashed) = (p.age_s, p.place, p.place.turn(), &mut p.flashed_s);
            let mut ask_for = |mine: &mut Option<f32>| {
                // What an effect does in the same instant is one flash, not one for each layer: a layer
                // may ride on the flash another was given, once. (A light that strobes inside that
                // instant asks for its second flash like any other.)
                if age - *flashed <= ONE_FLASH_S && mine.is_none_or(|m| m < *flashed) {
                    *mine = Some(age);
                    return true;
                }
                let yes = ask();
                if yes {
                    (*flashed, *mine) = (age, Some(age));
                }
                yes
            };
            let (scale, floor) = (p.scale, p.floor);
            let fade = p.ending_s.map_or(1.0, |s| (1.0 - s / FADE_S).max(0.0));
            for (i, (l, run)) in layers.iter().zip(&mut p.layers).enumerate() {
                match l {
                    Layer::Particles { effect: row, at_s, for_s, from, amount, size, speed, tint } => {
                        let on = age >= *at_s && (*for_s <= 0.0 || age < at_s + for_s) && p.ending_s.is_none();
                        let at = place.at + turn * (Vec3::from(*from) * scale.size);
                        let own = |def: &EmitterDef| own_row(def, Scale { amount: amount * scale.amount, size: size * scale.size, speed: speed * scale.speed, light: scale.light }, *tint);
                        if on && !run.begun {
                            let Some(def) = particles.def(row).cloned() else {
                                run.begun = true;
                                continue;
                            };
                            let mine = own(&def);
                            let shown = mine.as_ref().unwrap_or(&def);
                            // Particles that come all at once, or for less than a second, are a flash when they are
                            // bright or soon gone; smoke that rises and dust kicked up are not.
                            let brief = *for_s > 0.0 && *for_s < 1.0;
                            let flash = (def.burst > 0 || brief) && (shown.glow() >= FLASH_STEP || shown.life().0 < 1.0 / MOST_PAST);
                            let yes = !flash || ask_for(&mut run.flashed_s);
                            if !yes && def.burst == 0 {
                                // It comes when it may, if its time is not over by then.
                                continue;
                            }
                            run.begun = true;
                            let id = particles.start(row, at, place.space);
                            if let Some(e) = particles.get_mut(id) {
                                (e.own, e.brief, e.turn, e.up, e.floor) = (mine, brief, turn, place.up, floor);
                            }
                            run.emitter = Some(id);
                            if yes {
                                particles.burst(id);
                            }
                        } else if let Some(id) = run.emitter {
                            let row = if changed { particles.def(row).cloned() } else { None };
                            match particles.get_mut(id) {
                                Some(e) => {
                                    if let Some(def) = &row {
                                        e.own = own(def);
                                    }
                                    (e.position, e.turn, e.up, e.floor) = (at, turn, place.up, floor);
                                    e.streams &= on;
                                }
                                None => run.emitter = None,
                            }
                        }
                    }
                    Layer::Light { at_s, for_s, strength, waver, color, power, .. } => {
                        // A ceiling lamp, 6, lights a white wall near it to about white.
                        let loud = (power * most(*color) * scale.light / 6.0).max(1.0);
                        let flicker = 1.0 + waver_at(age, (p.id * 7 + i as u64) as f32) * waver.min(FLASH_STEP * 0.45 / loud);
                        let want = strong(age, (*at_s, *for_s, 0.0), strength) * fade * flicker;
                        run.bright = run.rise.strength(want, 1.0, loud, &mut || ask_for(&mut run.flashed_s));
                    }
                    Layer::Surface(s) => {
                        let want = strong(age, (s.at_s, s.for_s, s.rise_s), &s.strength) * fade;
                        let t = through(age, s.at_s, s.for_s);
                        (run.grown, run.gone) = (grown(&s.grow, t), gone(s, t));
                        let across = run.grown / s.grow.iter().copied().fold(if s.grow.is_empty() { 1.0 } else { 1.0e-6 }, f32::max);
                        let shown = across * across * (1.0 - run.gone);
                        let loud = s.light * (s.face * most(s.color)).max(s.edge * most(s.edge_color)) * scale.light;
                        run.bright = run.rise.strength(want, shown, loud, &mut || ask_for(&mut run.flashed_s));
                    }
                    Layer::Beam(b) => {
                        let want = strong(age, (b.at_s, b.for_s, b.rise_s), &b.strength) * fade;
                        run.bright = run.rise.strength(want, 1.0, b.light * most(b.color) * scale.light, &mut || ask_for(&mut run.flashed_s));
                    }
                    Layer::Trail(t) => {
                        let want = strong(age, (t.at_s, t.for_s, 0.0), &t.strength) * fade;
                        run.bright = run.rise.strength(want, 1.0, t.light * most(t.color) * scale.light, &mut || ask_for(&mut run.flashed_s));
                        run.path.iter_mut().for_each(|p| p.1 += dt);
                        run.path.retain(|p| p.1 < t.lasts_s);
                        let (sin, cos) = if t.circle_s > 0.0 { (age / t.circle_s.max(1.0 / MOST_PAST) * std::f32::consts::TAU).sin_cos() } else { (0.0, 1.0) };
                        let at = place.at + turn * ((Vec3::from(t.from) + Vec3::new(cos, 0.0, sin) * t.circle_m) * scale.size);
                        if want > 0.0 && run.path.last().is_none_or(|l| l.0.distance(at) > 0.01) {
                            run.path.push((at, 0.0));
                        }
                    }
                    Layer::Bend(b) => {
                        // It gives no light, and one that came and went would make light and dark change places.
                        let want = if still { 0.0 } else { strong(age, (b.at_s, b.for_s, b.rise_s), &b.strength) * fade };
                        run.bright = run.rise.strength(want, 1.0, 1.0, &mut || ask_for(&mut run.flashed_s));
                    }
                    Layer::Look { at_s, for_s, strength, look, .. } => {
                        let want = strong(age, (*at_s, *for_s, 0.0), strength) * fade;
                        run.bright = run.rise.strength(want, 1.0, super::effect_looks::all().loud(look), &mut || ask_for(&mut run.flashed_s));
                    }
                    Layer::Sound { id, at_s } => {
                        if age >= *at_s && !run.begun {
                            run.begun = true;
                            sounds.push((p.id, id.clone(), place));
                        }
                    }
                }
            }
            p.age_s += dt;
            p.hits.iter_mut().for_each(|h| h.1 += dt);
            p.hits.retain(|h| h.1 < HIT_S);
            if let Some(s) = &mut p.ending_s {
                *s += dt;
            } else if effect.lasts_s > 0.0 && p.age_s >= effect.lasts_s {
                p.ending_s = Some(0.0);
            }
        }
        self.playing.retain(|p| {
            let over = p.ending_s.is_some_and(|s| s > FADE_S);
            if over {
                for e in p.layers.iter().filter_map(|l| l.emitter) {
                    particles.end(e);
                }
            }
            !over
        });
        sounds
    }

    /// The lights that are on now, in render space: `frames` is where the home and the ground are drawn.
    pub fn lights(&self, still: bool, frames: &Frames) -> Vec<RoomLight> {
        let mut out = Vec::new();
        for p in &self.playing {
            let (Some(effect), Some((turn, step))) = (self.live.get(&p.effect), frames.of(p.place.space)) else { continue };
            for (l, run) in effect.layers(still).iter().zip(&p.layers) {
                if let Layer::Light { from, color, power, reach_m, .. } = l {
                    // Only what is dark is left out: a thousandth of a light of a thousand is a sixth of a white
                    // wall, and the flash guard would not know that it went out.
                    if run.bright > 0.0 {
                        let at = p.place.at + p.place.turn() * (Vec3::from(*from) * p.scale.size);
                        out.push(RoomLight::point(turn * at + step, (*color).into(), power * p.scale.light * run.bright, reach_m * p.scale.size));
                    }
                }
            }
        }
        out
    }

    /// The look the effects put on the picture of somebody standing in one of them, and how much of it:
    /// `eye` is where theirs is in each frame. The strongest, when there are several.
    pub fn look(&self, still: bool, eye: impl Fn(Space) -> Option<Vec3>) -> Option<(&str, f32)> {
        let mut most: Option<(&str, f32)> = None;
        for p in &self.playing {
            let (Some(effect), Some(eye)) = (self.live.get(&p.effect), eye(p.place.space)) else { continue };
            let from = eye - p.place.at;
            let up = p.place.up.normalize_or(Vec3::Y);
            let high = from.dot(up);
            for (l, run) in effect.layers(still).iter().zip(&p.layers) {
                let Layer::Look { look, within_m, .. } = l else { continue };
                // Inside its column, from its foot to well over a person's head.
                let inside = (0.0..=3.0 * p.scale.size).contains(&high) && (from - up * high).length() <= within_m * p.scale.size;
                if inside && run.bright > most.map_or(0.0, |m| m.1) {
                    most = Some((look, run.bright));
                }
            }
        }
        most
    }

    /// The surfaces, beams, trails and bends to draw now, in render space, seen from `eye`; `measured` is the one
    /// whose cost is being read.
    pub fn pieces(&self, still: bool, frames: &Frames, eye: Vec3, measured: Option<PlayId>) -> Pieces {
        let mut out = Pieces::default();
        for p in &self.playing {
            let (Some(effect), Some((turn, step))) = (self.live.get(&p.effect), frames.of(p.place.space)) else { continue };
            let mine = measured == Some(p.id);
            let here = |v: Vec3| turn * v + step;
            let own = |v: (f32, f32, f32)| p.place.at + p.place.turn() * (Vec3::from(v) * p.scale.size);
            let speed = p.scale.speed;
            let age = p.age_s * speed;
            for (i, (l, run)) in effect.layers(still).iter().zip(&p.layers).enumerate() {
                if run.bright <= 0.0 {
                    continue;
                }
                let bright = run.bright * p.scale.light;
                match l {
                    Layer::Surface(s) => {
                        let now = Now { bright, grown: run.grown, gone: run.gone, age_s: p.age_s, speed };
                        let hits: Vec<_> = p.hits.iter().map(|(at, ago)| (here(*at), *ago)).collect();
                        let at = here(own(s.from));
                        out.surface(s.form, Instance::of(s, at, turn * p.place.turn(), p.scale.size, now, &hits), at.distance(eye), mine);
                    }
                    Layer::Beam(b) => {
                        let (from, to) = (here(own(b.from)), here(p.place.to.unwrap_or_else(|| own(b.to))));
                        let paint = Paint { width_m: b.width_m * p.scale.size, color: Vec3::from(b.color) * b.light * bright, covers: b.covers, beads: b.beads, beads_run: age * b.beads_speed * held(b.beads * b.beads_speed * speed) };
                        let seed = (p.id as u32).wrapping_mul(31).wrapping_add(i as u32);
                        let main: Vec<Vec3> = if b.jagged > 0.0 {
                            // From one way over into the next, never in a jump: a bolt that is here now and there a
                            // moment later is two flashes.
                            let ways = if b.again_s > 0.0 { age / b.again_s.max(speed / MOST_PAST) } else { 0.0 };
                            let way = |k: u32| bolt(from, to, b.jagged, 5, seed.wrapping_add(k.wrapping_mul(977)));
                            let (k, x) = (ways as u32, ways.fract());
                            way(k).into_iter().zip(way(k + 1)).map(|(a, b)| a.lerp(b, x * x * (3.0 - 2.0 * x))).collect()
                        } else {
                            (0..=8).map(|k| from.lerp(to, k as f32 / 8.0)).collect()
                        };
                        let away = from_line(eye, from, to);
                        let thin = |points: &[Vec3], (wide, bright): (f32, f32), end: f32| -> Vec<(Vec3, f32, f32)> {
                            let last = (points.len() - 1).max(1) as f32;
                            points.iter().enumerate().map(|(k, at)| (*at, wide * (1.0 + (end - 1.0) * k as f32 / last), bright)).collect()
                        };
                        for f in forks(&main, b.forks, b.jagged, seed) {
                            out.strip(&thin(&f, (0.5, 0.6), 0.1), paint, away, mine);
                        }
                        out.strip(&thin(&main, (1.0, 1.0), if b.jagged > 0.0 { 0.6 } else { 1.0 }), paint, away, mine);
                    }
                    Layer::Trail(t) => {
                        let paint = Paint { width_m: t.width_m * p.scale.size, color: Vec3::from(t.color) * t.light * bright, covers: t.covers, beads: 0.0, beads_run: 0.0 };
                        let points: Vec<_> = run.path.iter().map(|(at, ago)| (here(*at), 1.0 - ago / t.lasts_s.max(0.01), 1.0 - ago / t.lasts_s.max(0.01))).collect();
                        if let Some(head) = points.last() {
                            out.strip(&points, paint, head.0.distance(eye), mine);
                        }
                    }
                    Layer::Bend(b) => {
                        let size = p.scale.size * grown(&b.grow, through(p.age_s, b.at_s, b.for_s));
                        out.bends.push(Bent::of(b, here(own(b.from)), turn * p.place.turn() * Vec3::Y, size, bright, age));
                    }
                    Layer::Particles { .. } | Layer::Light { .. } | Layer::Look { .. } | Layer::Sound { .. } => {}
                }
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "effect_player_tests.rs"]
mod tests;

#[cfg(all(test, feature = "native"))]
#[path = "effect_gallery.rs"]
mod gallery;
