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
//! - AT MOST THREE FLASHES A SECOND on the whole screen. How strong a layer is and how big goes through
//!   [`Running::show`], which asks the screen's guard (`flash_guard.rs`) before it lets any point of the screen
//!   brighten; particles that come out together ask too. Told no, the light stays as dim as it was
//!   and the particles do not come, while the sound and the rest still do. So a curve written to strobe is simply
//!   not drawn as one. And what moves in a layer, its lines, its patches, its beads, a bolt from one way to the
//!   next, goes past a point too seldom to make it flicker (`flash_guard.rs` `MOST_PAST`).
//! - REDUCE MOTION has a version of every effect: `still` says which, and a file without it does not
//!   load, so nobody can forget it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use glam::{Mat3, Mat4, Quat, Vec3};

use super::effect_bend::{Bend, Bent};
use super::effect_flames::{Burning, Flames};
use super::effect_shapes::{bolt, cover, forks, Beam, Instance, Now, Paint, Pieces, Surface, Trail};
use super::flash_guard::{held, Ask, Yes, LIVES_S, MOST_PAST};
use super::light::RoomLight;
use super::smoke::{self, Flight, Smoke, SmokeLook, Wave, WaveLook};
use super::smoke_form::{self, ball_skin, cave_skin, Shape};
use crate::assets::ron_edit;
use super::particles::{EmitterDef, EmitterId, Frames, ParticleSystem, Space};
use super::player_suns::Suns;
use super::tone_curve::{tone_curve, tone_curve_inverse};

/// The folder of the files, under the data folder.
pub const DIR: &str = "effects";

/// How much more of the screen's white is a flash when it comes and goes: a tenth (WCAG 2.3.1).
const FLASH_STEP: f32 = 0.1;
/// How much all the effects TOGETHER may change a place without asking the flash guard, on the measure of [`Does::count`]:
/// what each may add must not make a flash with what the others add. With a [`RIPPLE`] of them all, on a saturated red
/// (1.6 times 0.034, and this), it stays under a tenth.
const UNASKED: f32 = 0.045;
/// How much brighter than its dimmest a light may be and still only be rippling, as a fire does: however many ripple at
/// once, the place grows no brighter than by this part, which is a thirtieth of the screen's white at most.
const RIPPLE: f32 = 1.1;
/// A saturated red counts so much more: for one a change of 20 in 320 is a flash, not a tenth (WCAG 2.3.1).
const RED: f32 = 1.6;
/// What neither grows nor is eaten away: how big it is, how much is gone, and whether that will change.
const AS_IT_IS: (f32, f32, bool) = (1.0, 0.0, false);
/// `RoomLight::intensity` for a power of 1 in an effect's file: 240 lumens sent all round.
pub const A_POWER: f32 = 240.0 / (4.0 * std::f32::consts::PI * super::light::LUX_PER_UNIT);
/// Two flashes closer together than this are one to the eye: an effect's burst and its light.
const ONE_FLASH_S: f32 = 0.08;
/// The tone curve (tone_curve.rs) at its steepest: how much more is shown for a little more light, and the most that
/// is shown for a light that grows by a part of itself. What [`seen`] is made of; its test holds them to the curve.
const STEEPEST: f32 = 1.81;
const MOST_FOR_A_PART: f32 = 0.36;

/// What a layer does to the screen at its full strength, at the point where it does most.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    /// It lights the place: so much falls on a white wall right against it (1 lights one to about white), and to the
    /// eyes that is so many times brighter than in a room under a few lamps ([`EffectPlayer::eyes`]).
    Lamp([f32; 3], f32),
    /// It glows, told as the screen shows it, and hides a part of what is behind it.
    Glow([f32; 3], f32),
    /// It gives no light of its own and changes the picture, by so much.
    Change(f32),
}

impl Does {
    /// How much of it there is, on its own scale.
    fn size(self) -> f32 {
        match self {
            // Not as the eyes see it: when they get used to the dark, that is no flash.
            Self::Lamp(c, _) => most(c),
            Self::Glow(c, hides) => most(c).max(hides),
            Self::Change(much) => much,
        }
    }

    /// Its light in the scene at a `part` of its strength. A glow is seen twice, its near side and its far one.
    fn light(self, part: f32) -> f32 {
        match self {
            Self::Lamp(c, eyes) => most(c) * eyes * part,
            Self::Glow(c, _) => 2.0 * light_shown(most(c) * part),
            Self::Change(_) => 0.0,
        }
    }

    /// Saturated red: four fifths of what the screen shows of it, or more, somewhere between dim and bright.
    fn red(self) -> bool {
        let (Self::Lamp(c, _) | Self::Glow(c, _)) = self else { return false };
        let red = |x: f32| {
            let [r, g, b] = c.map(|v| tone_curve(v * x));
            r >= 0.8 * (r + g + b)
        };
        c[0] > 2.0 * c[1].max(c[2]) && [0.03, 0.1, 0.3, 1.0, 3.0].map(|x| x / c[0]).into_iter().any(red)
    }

    /// How much of the screen's white it may change, over a dark place or a lit one, at a `part` of its strength.
    fn count(self, part: f32) -> f32 {
        let light = seen(self.light(part)) * if self.red() { RED } else { 1.0 };
        light
            + match self {
                Self::Lamp(..) => 0.0,
                Self::Glow(_, hides) => hidden(hides * part),
                Self::Change(much) => much * part,
            }
    }

    /// Does it hide some of what is behind it?
    fn hides(self) -> bool {
        matches!(self, Self::Glow(_, hides) if hides > 0.0)
    }

    /// Is going from the part `low` to the part `high` no more than a ripple? Only of light: what hides or changes the
    /// picture has no such leave.
    fn ripples(self, low: f32, high: f32) -> bool {
        let light = !self.hides() && !matches!(self, Self::Change(_));
        high <= low || light && self.light(high) <= self.light(low) * RIPPLE
    }
}

/// The light in the scene of a glow whose brightness is told as the screen shows it (07-tone-curve.wgsl's
/// `light_shown`).
fn light_shown(shown: f32) -> f32 {
    let peak = shown.max(1.0);
    tone_curve_inverse(shown / peak) * peak
}

/// The light a lamp throws on a white wall right against it, on a measure on which no step is smaller than it looks: as
/// a part of the screen's white, on whichever wall near or far it shows most. The curve makes much of a little light
/// and little of much, so a plain tenth of a white wall's light can look like nearly two.
fn seen(on_the_wall: f32) -> f32 {
    let bend = MOST_FOR_A_PART / STEEPEST;
    if on_the_wall <= bend { on_the_wall * STEEPEST } else { MOST_FOR_A_PART * (1.0 + (on_the_wall / bend).ln()) }
}

/// The same for what hides a `part` of the picture behind it, twice (its near side and its far one): the most the
/// screen changes by, whatever is behind, from a dim wall to a street in the sun.
fn hidden(part: f32) -> f32 {
    -2.0 * MOST_FOR_A_PART * (1.0 - part).max(1.0e-3).ln()
}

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
        /// 240 lumens each: a ceiling lamp is about 6.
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
    /// A thick smoke with tiny stars in it that trails what moves and lies round the feet of who stands.
    Smoke(SmokeLook),
    /// A fire with a body: its flames, the glow of what lies in it, and its own smoke.
    Flames(Flames),
    /// A wave of pressure: it pushes the smoke of every effect away. There is none with Reduce motion on.
    Wave(WaveLook),
    /// A look of `data/looks.ron` on the picture of whoever stands in the effect, for a moment.
    Look {
        look: String,
        #[serde(default)]
        at_s: f32,
        #[serde(default)]
        for_s: f32,
        /// How long one that goes on takes to come over the picture, seconds.
        #[serde(default)]
        rise_s: f32,
        #[serde(default)]
        strength: Vec<f32>,
        /// How far from its middle line somebody still stands in it, metres.
        #[serde(default = "one")]
        within_m: f32,
        /// Only for whoever it happens to: when it happens to somebody else, nobody beside them has it.
        #[serde(default)]
        own: bool,
    },
    /// A sound of `data/sounds.toml`, once.
    Sound {
        id: String,
        #[serde(default)]
        at_s: f32,
    },
    /// Water that is thrown, falls and lands, with the pool under it: a fountain of
    /// `data/water/fountains.ron` (renderer/moving_water/).
    Water {
        fountain: String,
        #[serde(default)]
        at_s: f32,
        #[serde(default)]
        for_s: f32,
        #[serde(default)]
        from: (f32, f32, f32),
        /// Whether its spouts are open. Closed, its water lies still.
        #[serde(default = "yes")]
        runs: bool,
    },
}

fn yes() -> bool {
    true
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
            Layer::Water { fountain, .. } => fountain.as_str(),
            _ => "",
        };
        (std::mem::discriminant(self), of)
    }

    /// What it does to the screen at its full strength, `light` times what the file has, before eyes that see a lamp
    /// `eyes` times as bright as in a lit room. (A glow is told as the screen shows it, whatever the eyes.)
    fn does(&self, light: f32, eyes: f32) -> Does {
        let of = |c: &(f32, f32, f32), much: f32| Vec3::from(*c) * (much * light);
        match self {
            // A wall right against it gets a third of its power (evaluate_light's 1 / PI), and in a small white room
            // about as much again from the other walls.
            Layer::Light { color, power, .. } => Does::Lamp(of(color, power / 2.0).to_array(), eyes),
            // Its face where its lines and its patches are brightest, and its rim over that, with the line where it
            // touches something and the glow of what is eaten away (effect_surface.wgsl).
            Layer::Surface(s) => {
                let even = 1.0 + s.uneven.max(0.0);
                let face = s.face * even * if s.lines > 0.0 { 2.66 } else { 1.0 };
                let edge = s.edge * even * (1.0 + f32::from(s.touch_m > 0.0) + 2.0 * f32::from(!s.gone.is_empty()));
                let own = of(&s.color, s.light * face) + of(&s.edge_color, s.light * edge);
                // A rainbow has every colour somewhere, each as bright as its own brightest.
                let all = own.lerp(Vec3::splat(own.max_element()), s.rainbow.clamp(0.0, 1.0));
                Does::Glow(all.to_array(), s.covers)
            }
            // Its hot middle on its own glow, and a bead there (effect_strip.wgsl).
            Layer::Beam(b) => Does::Glow(of(&b.color, b.light * if b.beads > 0.0 { 2.16 } else { 1.6 }).to_array(), b.covers),
            Layer::Trail(t) => Does::Glow(of(&t.color, t.light * 1.6).to_array(), t.covers),
            // It gives no light, and one that came and went would make light and dark change places.
            Layer::Bend(_) => Does::Change(1.0),
            Layer::Look { look, .. } => Does::Change(super::effect_looks::all().loud(look).max(1.0)),
            // Its hottest tongues, two of them one behind the other.
            Layer::Flames(f) => Does::Glow(of(&f.hot, f.look().light * 0.8).to_array(), 0.0),
            // Water gives no light of its own.
            // It comes a puff at a time over seconds, and its stars shine evenly.
            Layer::Particles { .. } | Layer::Sound { .. } | Layer::Smoke(_) | Layer::Water { .. } => Does::Change(0.0),
            // Its light is on what smoke there is, which is dark.
            Layer::Wave(w) => Does::Glow(of(&w.color, w.light * 0.3).to_array(), 0.0),
        }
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
            Layer::Smoke(s) => vec![
                ("color", three(&s.color)),
                ("edge_color", three(&s.edge_color)),
                ("edge_light", n(&s.edge_light)),
                ("behind_light", n(&s.behind_light)),
                ("thick", n(&s.thick)),
                ("lasts_s", n(&s.lasts_s)),
                ("wisps", n(&s.wisps)),
                ("stars", s.stars.to_string()),
                ("star_color", three(&s.star_color)),
                ("star_light", n(&s.star_light)),
                ("star_m", format!("{:?}", (s.star_m * 1.0e5).round() / 1.0e5)),
                ("cloud", n(&s.cloud)),
                ("billows", n(&s.billows)),
                ("glow", n(&s.glow)),
                ("moves", n(&s.moves)),
                ("bulges_m", n(&s.bulges_m)),
                ("wide_m", n(&s.wide_m)),
                ("widens_m", n(&s.widens_m)),
                ("streams", n(&s.streams)),
                ("curls", n(&s.curls)),
                ("turns", n(&s.turns)),
                ("flows", n(&s.flows)),
                ("inner_light", n(&s.inner_light)),
                ("room_light", n(&s.room_light)),
                ("heart", n(&s.heart)),
                ("steady", smoke_form::steady_words(&s.steady)),
            ],
            Layer::Flames(f) => vec![("hot", three(&f.hot)), ("cool", three(&f.cool)), ("foot", three(&f.foot)), ("show", f.show.text()), ("real", f.real.text())],
            Layer::Wave(w) => vec![("reach_m", n(&w.reach_m)), ("strong", n(&w.strong)), ("light", n(&w.light))],
            Layer::Look { .. } | Layer::Sound { .. } | Layer::Water { .. } => Vec::new(),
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
                &[s.flare, s.lines, s.lines_speed.abs(), s.uneven, s.uneven_m, s.uneven_speed.abs(), s.rainbow],
                &s.grow,
                &s.strength,
                &s.gone,
                &s.filled,
            ]
            .concat(),
            Layer::Beam(b) => [&away(&b.from)[..], &away(&b.to), &three(&b.color), &[b.at_s, b.for_s, b.rise_s, b.width_m, b.light, b.covers, b.jagged, b.again_s, b.beads, b.beads_speed.abs()], &b.strength].concat(),
            Layer::Trail(t) => [&away(&t.from)[..], &three(&t.color), &[t.at_s, t.for_s, t.lasts_s, t.width_m, t.light, t.covers, t.circle_m, t.circle_s], &t.strength].concat(),
            Layer::Bend(b) => [&away(&b.from)[..], &[b.at_s, b.for_s, b.rise_s, b.size_m, b.push], &b.grow, &b.strength].concat(),
            // The rest has bounds of its own (SmokeLook::check).
            Layer::Smoke(s) => vec![s.at_s, s.for_s],
            Layer::Flames(f) => f.all_numbers(),
            Layer::Wave(w) => [&away(&w.from)[..], &three(&w.color), &[w.at_s, w.for_s, w.reach_m, w.ahead_m, w.behind_m, w.strong, w.ripples as f32, w.light], &w.grow].concat(),
            Layer::Look { at_s, for_s, rise_s, strength, within_m, .. } => [&[*at_s, *for_s, *rise_s, *within_m][..], strength].concat(),
            Layer::Sound { at_s, .. } => vec![*at_s],
            Layer::Water { at_s, for_s, from, .. } => [&away(from)[..], &[*at_s, *for_s]].concat(),
        }
    }
}

/// What the effect is while Reduce motion or Soften flashes is on. Every file says so.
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
        if self.layers.iter().chain(self.instead()).any(|l| matches!(l, Layer::Surface(s) if !s.gone.is_empty() && !s.filled.is_empty())) {
            return Err("a surface is either eaten away (gone) or fills (filled), not both".into());
        }
        for l in self.layers.iter().chain(self.instead()) {
            match l {
                Layer::Smoke(s) => s.check()?,
                Layer::Flames(f) => f.check()?,
                _ => {}
            }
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

/// How the layers of one effect ask the flash guard, this frame.
struct Asks<'a> {
    /// The flash it was let make last, and when, by its own clock: what comes up with it is a part of it.
    flash: &'a mut Option<(Yes, f32)>,
    /// When its last flash of any kind began, by the same clock.
    began: &'a mut Option<f32>,
    age: f32,
    /// Reduce motion is on.
    still: bool,
    guard: &'a mut dyn FnMut(Ask) -> Option<Yes>,
}

impl Asks<'_> {
    /// May it flash? One that `joins` is a part of the effect's flash that is coming up, when there is one.
    fn flash(&mut self, joins: bool) -> Option<Yes> {
        if let Some((yes, _)) = self.flash.filter(|_| joins) {
            if let Some(yes) = (self.guard)(Ask::GoesOn(yes)) {
                return Some(yes);
            }
        }
        let yes = (self.guard)(Ask::New { still: self.still })?;
        *self.began = Some(self.age);
        if joins {
            *self.flash = Some((yes, self.age));
        }
        Some(yes)
    }

    /// May particles come out together? They are a part of whatever began to flash in the same moment, be it a light or
    /// a ring that grows; they are gone again when a light would still be up, so they join nothing older.
    fn burst(&mut self) -> bool {
        if self.began.is_some_and(|at| self.age - at <= ONE_FLASH_S) {
            return true;
        }
        *self.flash = None;
        self.flash(true).is_some()
    }

    /// This light has gone down again: nothing more comes up with it.
    fn over(&mut self, yes: Option<Yes>) {
        *self.flash = self.flash.filter(|f| Some(f.0) != yes);
    }
}

/// Names one effect being played.
pub type PlayId = u64;

/// A fountain an effect has standing somewhere (`Layer::Water`).
#[derive(Clone, Debug, PartialEq)]
pub struct Water {
    /// The same from frame to frame.
    pub id: u64,
    pub fountain: String,
    pub size: f32,
    pub runs: bool,
    /// From its own metres to render space.
    pub into: Mat4,
    pub space: Space,
}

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
    /// How its body flies, for its smoke: known for a ghost, and otherwise made out from how the place moves.
    pub flies: Option<Flight>,
    pub space: Space,
}

impl Place {
    /// On the home, standing up, in its own metres.
    pub fn home(at: Vec3) -> Self {
        Self { at, along: Vec3::ZERO, up: Vec3::Y, to: None, flies: None, space: Space::Home }
    }

    /// In render space, with the up of the ground there.
    pub fn render(at: Vec3, up: Vec3) -> Self {
        Self { at, along: Vec3::ZERO, up, to: None, flies: None, space: Space::Render }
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
    /// How strong it is now, as a part of its whole strength; how big, a part of its size; and how much of it is eaten
    /// away: as far as the flash guard let it.
    bright: f32,
    grown: f32,
    gone: f32,
    /// The flash it was let make last, how strong it was at its brightest, and how strong at its dimmest since.
    yes: Option<Yes>,
    top: f32,
    low: f32,
    /// Has it been growing smaller, and has more of it been eaten away?
    less: (bool, bool),
    /// How much it is above its dimmest without having asked, as [`Does::count`] has it.
    unasked: f32,
    /// What it is a part of ([`Does::size`]): its numbers change at its stand on the street, and in its file.
    size: f32,
    /// Where a trail has been, the oldest first, and how long ago each was.
    path: Vec<(Vec3, f32)>,
    /// The smoke that came off its body and the wisps that did, how the body flew last, and how fast its place goes.
    smoke: Option<Box<[smoke::Trail; 2]>>,
    flies: Option<Flight>,
    goes: Vec3,
}

impl Running {
    /// A layer that begins in an effect `age` old: a sound whose moment is past is not made up for.
    fn of(l: &Layer, age: f32) -> Self {
        let (kind, of) = l.kind();
        Self { kind: Some((kind, of.to_string())), begun: matches!(l, Layer::Sound { at_s, .. } if age > *at_s), ..Default::default() }
    }

    /// How something flies of which only its place is known: as its place goes, 8 m a second as its fastest.
    fn flight(&mut self, at: Vec3, up: Vec3, dt: f32) -> Flight {
        let was = self.path.pop().map_or(at, |(was, _)| was);
        self.path.push((at, 0.0));
        self.goes += ((at - was) / dt.max(1.0e-3) - self.goes) * (dt / 0.2).min(1.0);
        let up = up.normalize_or(Vec3::Y);
        let side = up.any_orthonormal_vector();
        Flight { way: self.goes.normalize_or(side), pace: (self.goes.length() / 8.0).min(1.0), up, feet: up * -smoke::CHEST_M }
    }

    fn is(&self, l: &Layer) -> bool {
        self.kind.as_ref().is_some_and(|(kind, of)| (*kind, of.as_str()) == l.kind())
    }

    /// Show it `want` strong, `grown` big and `gone` eaten away, as far as the flash guard lets it; `grows` says that it
    /// will not stay so big. It may fall as it likes and ripple as a fire does. What it adds beyond that comes out of
    /// what all the effects together may add unasked (`others` is what the rest of them do); when that is used up it asks, and
    /// until it is told yes it goes back to its dimmest and stays as big as it was. (Once it was a tenth for each: 30 of
    /// them made ten flashes in a second.)
    fn show(&mut self, want: f32, (grown, gone, grows): (f32, f32, bool), does: Does, others: f32, asks: &mut Asks) {
        self.unasked = 0.0;
        if want <= 0.0 {
            asks.over(self.yes);
            (self.bright, self.grown, self.gone, self.yes, self.top, self.low) = (0.0, grown, gone, None, 0.0, 0.0);
            return;
        }
        // What it was is that much more or less of what it is.
        let was = self.size / does.size().max(1.0e-9);
        (self.top, self.low, self.size) = (self.top * was, (self.low * was).min(want), does.size());
        // Its edge goes over the screen: each point it passes flashes, whatever its strength.
        let moves = if self.bright > 0.0 { (grown, gone) != (self.grown, self.gone) } else { grows };
        // When it grows again after it shrank, or comes back after it was eaten away, it passes them all again.
        let again = self.bright > 0.0 && (grown > self.grown && self.less.0 || gone < self.gone && self.less.1);
        let fell = !does.ripples(self.low, self.top);
        if fell {
            asks.over(self.yes);
        }
        let rises = !does.ripples(self.low, want);
        // Still the same flash: it comes up, or it moves.
        let goes_on = !again && if fell { moves && !rises } else { moves || want > self.top };
        if let Some(yes) = self.yes.filter(|_| goes_on) {
            self.yes = (asks.guard)(Ask::GoesOn(yes));
            if self.yes.is_some() {
                if !fell {
                    self.top = self.top.max(want);
                    self.low = self.top;
                }
                self.is_now(want, grown, gone);
                return;
            }
        }
        if rises || moves {
            let more = does.count(want) - if moves { 0.0 } else { does.count(self.low) };
            if others + more < UNASKED {
                self.unasked = more;
            } else {
                // What moves or hides makes a flash of its own.
                let yes = asks.flash(!moves && !does.hides());
                if yes.is_none() {
                    self.bright = self.low;
                    return;
                }
                (self.yes, self.top, self.low) = (yes, want, want);
            }
        }
        self.is_now(want, grown, gone);
    }

    fn is_now(&mut self, bright: f32, grown: f32, gone: f32) {
        let was = self.bright > 0.0;
        self.less = (
            was && if grown == self.grown { self.less.0 } else { grown < self.grown },
            was && if gone == self.gone { self.less.1 } else { gone > self.gone },
        );
        (self.bright, self.grown, self.gone) = (bright, grown, gone);
    }
}

/// One effect being played.
struct Playing {
    id: PlayId,
    effect: String,
    place: Place,
    /// How the frame it is played in lies in the scene, at its place (`keep_lamps`): a turn and an offset.
    lies: Option<(Quat, Vec3)>,
    /// The skin its smoke comes off, metres from its place; none: a plain body's.
    skin: Vec<smoke::Skin>,
    floor: Option<f32>,
    age_s: f32,
    /// Asked to end: nothing more begins, and the lights go out over `FADE_S`.
    ending_s: Option<f32>,
    layers: Vec<Running>,
    /// Which of its versions they are of, and the frame it was last in.
    still: bool,
    space: Space,
    /// The flash it was let make last, and when, by its own clock ([`Asks`]).
    flash: Option<(Yes, f32)>,
    began: Option<f32>,
    /// Where something struck it, how long ago, and the flash that is.
    hits: Vec<(Vec3, f32, Yes)>,
    scale: Scale,
    /// The versions of the effects and of the particle rows its emitters' own rows were made from.
    from: (u64, u64),
}

/// How much of each lamp is lit when only `at_most` may be, by what each is worth: the best are whole, and one that is
/// only just among them is dim and grows as it counts for more, so that none goes on or off as you walk past.
fn lit_parts(worth: &[f32], at_most: usize) -> Vec<f32> {
    let mut best = worth.to_vec();
    best.sort_by(|a, b| b.total_cmp(a));
    let Some(line) = best.get(at_most) else { return vec![1.0; worth.len()] };
    // Whole from half as much again as the first that is left out.
    worth.iter().map(|w| ((w / line.max(1.0e-9) - 1.0) * 2.0).clamp(0.0, 1.0)).collect()
}

/// How long the lights of an effect that is ended take to go out.
const FADE_S: f32 = 0.4;

/// The most smokes in one picture, the nearest: each has a million cells. A body's smoke and its wisps are two.
const MOST_SMOKES: usize = 8;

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
    /// How much of each lamp is lit (`keep_lamps`), by whose it is and its layer; one that is not here is whole.
    lit: BTreeMap<(PlayId, usize), f32>,
    /// What light is multiplied by for the eyes (exposure.rs); None is a room under a few ceiling lamps.
    exposure: Option<f32>,
    /// The suns the players are on the floor map (`player_suns.rs`). They are painted with the effects, and no part of the
    /// count of flashes: nothing about one is quicker than a turn in half a minute.
    pub suns: Suns,
    /// Another most of smokes in one picture than [`MOST_SMOKES`]: to see what a crowd costs (engine/cloud_panel.rs).
    pub most_smokes: Option<usize>,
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
fn most(c: [f32; 3]) -> f32 {
    c.into_iter().fold(0.0, f32::max)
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

/// How much of a surface is not there at `t`, 0 to 1: eaten away, or not filled yet. To the eye that is one thing.
fn gone(s: &Surface, t: f32) -> f32 {
    if !s.filled.is_empty() {
        1.0 - curve(&s.filled, t)
    } else if s.gone.is_empty() {
        0.0
    } else {
        curve(&s.gone, t)
    }
}

/// How far a point is from the nearest of a line's.
fn from_line(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1.0e-9)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// How long a surface shows that something struck it.
const HIT_S: f32 = 1.2;

/// A slow uneven wave between -1 and 1: three sines that never line up.
fn waver_at(t: f32, seed: f32) -> f32 {
    ((t * 7.3 + seed).sin() + (t * 11.9 + seed * 2.1).sin() + (t * 4.1 + seed * 0.7).sin()) / 3.0
}

/// The point a smoke hangs on: what the game says of the body that flies, or a chest above the place somebody stands at.
fn chest(place: &Place, size: f32) -> Vec3 {
    place.at + if place.flies.is_some() { Vec3::ZERO } else { place.up.normalize_or(Vec3::Y) * (smoke::CHEST_M * size) }
}

/// A wave that is out, the frame it is played in, and how that lies in the scene.
type Out = (Space, Option<(Quat, Vec3)>, Wave);

/// The nearest wave that is out, in the metres of what is played here, wherever either is: somebody wakes aboard, and their ghost's smoke hangs in
/// the scene.
fn pushes(waves: &[Out], place: &Place, lies: Option<(Quat, Vec3)>, size: f32) -> Option<Wave> {
    let mine = chest(place, size);
    let here = |(space, of, w): &Out| -> Option<(Vec3, Wave)> {
        if *space == place.space {
            return Some((w.from, *w));
        }
        let ((turn, step), (own, off)) = ((*of)?, lies?);
        Some((own.inverse() * (turn * w.from + step - off), *w))
    };
    let (from, w) = waves.iter().filter_map(here).min_by(|a, b| a.0.distance_squared(mine).total_cmp(&b.0.distance_squared(mine)))?;
    Some(Wave { from: (from - mine) / size, edge_m: w.edge_m / size, ahead_m: w.ahead_m / size, behind_m: w.behind_m / size, ..w })
}

impl EffectPlayer {
    /// The waves of pressure that are out, each in the frame it is played in: for all that one pushes.
    pub fn waves(&self) -> Vec<Out> {
        let mut out = Vec::new();
        for p in &self.playing {
            let layers = self.live.get(&p.effect).map_or(&[][..], |e| e.layers(p.still));
            for (l, run) in layers.iter().zip(&p.layers) {
                if let (Layer::Wave(w), true) = (l, run.bright > 0.0) {
                    let from = p.place.at + p.place.turn() * (Vec3::from(w.from) * p.scale.size);
                    out.push((p.place.space, p.lies, w.now(from, grown(&w.grow, through(p.age_s, w.at_s, w.for_s)), run.bright, p.scale.size)));
                }
            }
        }
        out
    }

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
            lies: None,
            skin: Vec::new(),
            floor: None,
            age_s: 0.0,
            ending_s: None,
            layers: Vec::new(),
            still: false,
            space: place.space,
            flash: None,
            began: None,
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

    /// What the smoke of an effect has the shape of.
    pub fn shape_of(&self, effect: &str) -> Shape {
        let all = self.live.get(effect).into_iter().flat_map(|e| e.layers(false));
        all.filter_map(|l| if let Layer::Smoke(s) = l { Some(s.shape) } else { None }).find(|s| *s != Shape::Trail).unwrap_or_default()
    }

    /// The effects that are a smoke with a shape, a body first, then a ball, then a hollow: what a ghost can be.
    pub fn shaped(&self) -> Vec<String> {
        let mut all: Vec<(u8, &String)> = self.live.keys().map(|k| (self.shape_of(k) as u8, k)).filter(|(s, _)| *s != Shape::Trail as u8).collect();
        all.sort();
        all.into_iter().map(|(_, k)| k.clone()).collect()
    }

    /// The skin its smoke comes off this frame, metres from its place.
    pub fn comes_off(&mut self, id: PlayId, skin: Vec<smoke::Skin>) {
        if let Some(p) = self.playing.iter_mut().find(|p| p.id == id) {
            p.skin = skin;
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
    pub fn hit(&mut self, id: PlayId, way: Vec3, still: bool, ask: &mut dyn FnMut(Ask) -> Option<Yes>) -> bool {
        let Some(p) = self.playing.iter_mut().find(|p| p.id == id) else { return false };
        let layers = self.live.get(&p.effect).map_or(&[][..], |e| e.layers(still));
        let Some(s) = layers.iter().find_map(|l| if let Layer::Surface(s) = l { Some(s) } else { None }) else { return false };
        let turn = p.place.turn();
        let own = turn.inverse() * way.normalize_or(Vec3::Y);
        // From the middle out: half its size, or all of a dome's height.
        let half = Vec3::from(s.size) * if s.form == super::effect_shapes::Form::Dome { Vec3::new(0.5, 1.0, 0.5) } else { Vec3::splat(0.5) };
        let Some(yes) = ask(Ask::New { still }) else { return false };
        if p.hits.len() == super::effect_shapes::HITS {
            p.hits.remove(0);
        }
        p.hits.push((p.place.at + turn * ((Vec3::from(s.from) + own * half) * p.scale.size), 0.0, yes));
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

    /// Before `step`: of the lamps that may be on now, light only the `at_most` that can light the place round `eye` best
    /// (Settings, Graphics, Effects). What each CAN give counts and not what it gives this moment, or one lamp's flash
    /// would put others out and on again; and what comes back is asked about in `step` like any other light.
    pub fn keep_lamps(&mut self, still: bool, frames: &Frames, eyes: &[Vec3], at_most: usize) {
        let mut on = Vec::new();
        for p in &mut self.playing {
            p.lies = frames.of(p.place.space, p.place.at);
            let (Some(effect), Some((turn, step))) = (self.live.get(&p.effect), p.lies) else { continue };
            for (i, l) in effect.layers(still).iter().enumerate() {
                let Layer::Light { at_s, for_s, from, color, power, .. } = l else { continue };
                let age = p.age_s - at_s;
                if age >= 0.0 && (*for_s <= 0.0 || age < *for_s) {
                    let at = turn * (p.place.at + p.place.turn() * (Vec3::from(*from) * p.scale.size)) + step;
                    let near = eyes.iter().map(|eye| at.distance_squared(*eye)).fold(f32::INFINITY, f32::min);
                    on.push(((p.id, i), power * most((*color).into()) * p.scale.light / (1.0 + near)));
                }
            }
        }
        let parts = lit_parts(&on.iter().map(|(_, worth)| *worth).collect::<Vec<_>>(), at_most);
        self.lit = on.into_iter().zip(parts).map(|((lamp, _), part)| (lamp, part)).collect();
    }

    /// Before `step`: what light is multiplied by for the eyes this frame. By night a lamp's step is far brighter to them
    /// than by day, and the flash guard has to know.
    pub fn seen_with(&mut self, exposure: f32) {
        self.exposure = Some(exposure);
    }

    /// How many times brighter the eyes see a lamp than in a room under a few ceiling lamps, where a power of 1 lights a
    /// white wall beside it about as the screen shows a third of its white. Never less than there: by day a lamp is next
    /// to nothing, but it is what an effect's other parts come up with as one flash.
    fn eyes(&self) -> f32 {
        self.exposure.map_or(1.0, |e| (e * A_POWER).max(1.0))
    }

    /// Let `dt` seconds pass. `still` is Reduce motion; `ask` is the screen's flash guard. The sounds
    /// that begin now come back: whose, which and where.
    pub fn step(&mut self, dt: f32, still: bool, particles: &mut ParticleSystem, ask: &mut dyn FnMut(Ask) -> Option<Yes>) -> Vec<(PlayId, String, Place)> {
        self.suns.step(dt);
        let (mut sounds, eyes, waves) = (Vec::new(), self.eyes(), self.waves());
        // What all of them together add to the light now, without having asked.
        let mut unasked: f32 = self.playing.iter().flat_map(|p| &p.layers).map(|l| l.unasked).sum();
        for p in &mut self.playing {
            let Some(effect) = self.live.get(&p.effect) else {
                // Its file is gone: it goes out like one that was ended.
                *p.ending_s.get_or_insert(0.0) += dt;
                p.layers.iter_mut().for_each(|l| l.smoke = None);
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
                    run.smoke = None;
                    if let Some(e) = run.emitter.take() {
                        run.begun = !particles.get_mut(e).is_some_and(|e| e.streams);
                        particles.end(e);
                    }
                }
            }
            let (age, place, turn) = (p.age_s, p.place, p.place.turn());
            // Its flash may be joined in the moment it begins, and for as long as a light of it is up.
            p.flash = p.flash.filter(|(yes, at)| age - at <= ONE_FLASH_S || p.layers.iter().any(|l| l.yes == Some(*yes)));
            // Where it was struck a ring runs out over it.
            p.hits.iter().for_each(|h| _ = ask(Ask::GoesOn(h.2)));
            let mut asks = Asks { flash: &mut p.flash, began: &mut p.began, age, still, guard: &mut *ask };
            let (scale, floor) = (p.scale, p.floor);
            let fade = p.ending_s.map_or(1.0, |s| (1.0 - s / FADE_S).max(0.0));
            for (i, (l, run)) in layers.iter().zip(&mut p.layers).enumerate() {
                unasked -= run.unasked;
                let does = l.does(scale.light, eyes);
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
                            let flash = (def.burst > 0 || brief) && (shown.glow() >= UNASKED || shown.life().0 < LIVES_S);
                            let yes = !flash || asks.burst();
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
                    Layer::Light { at_s, for_s, strength, waver, .. } => {
                        let flicker = 1.0 + waver_at(age, (p.id * 7 + i as u64) as f32) * waver.min(FLASH_STEP * 0.45);
                        let lit = self.lit.get(&(p.id, i)).copied().unwrap_or(1.0);
                        let want = strong(age, (*at_s, *for_s, 0.0), strength) * fade * flicker * lit;
                        run.show(want, AS_IT_IS, does, unasked, &mut asks);
                    }
                    Layer::Surface(s) => {
                        let want = strong(age, (s.at_s, s.for_s, s.rise_s), &s.strength) * fade;
                        let t = through(age, s.at_s, s.for_s);
                        run.show(want, (grown(&s.grow, t), gone(s, t), s.grow.len() + s.gone.len() + s.filled.len() > 1), does, unasked, &mut asks);
                    }
                    Layer::Flames(f) => {
                        let want = strong(age, (f.at_s, f.for_s, f.rise_s), &[]) * fade;
                        run.show(want, AS_IT_IS, does, unasked, &mut asks);
                    }
                    Layer::Beam(b) => {
                        let want = strong(age, (b.at_s, b.for_s, b.rise_s), &b.strength) * fade;
                        run.show(want, AS_IT_IS, does, unasked, &mut asks);
                    }
                    Layer::Trail(t) => {
                        let want = strong(age, (t.at_s, t.for_s, 0.0), &t.strength) * fade;
                        run.show(want, AS_IT_IS, does, unasked, &mut asks);
                        run.path.iter_mut().for_each(|p| p.1 += dt);
                        run.path.retain(|p| p.1 < t.lasts_s);
                        let (sin, cos) = if t.circle_s > 0.0 { (age / t.circle_s.max(1.0 / MOST_PAST) * std::f32::consts::TAU).sin_cos() } else { (0.0, 1.0) };
                        let at = place.at + turn * ((Vec3::from(t.from) + Vec3::new(cos, 0.0, sin) * t.circle_m) * scale.size);
                        if want > 0.0 && run.path.last().is_none_or(|l| l.0.distance(at) > 0.01) {
                            run.path.push((at, 0.0));
                        }
                    }
                    Layer::Bend(b) => {
                        let want = if still { 0.0 } else { strong(age, (b.at_s, b.for_s, b.rise_s), &b.strength) * fade };
                        let size = grown(&b.grow, through(age, b.at_s, b.for_s));
                        run.show(want, (size, 0.0, b.grow.len() > 1), does, unasked, &mut asks);
                    }
                    Layer::Smoke(s) => {
                        let s = &s.as_drawn();
                        let mut flies = place.flies.unwrap_or_else(|| run.flight(place.at, place.up, dt));
                        let plain;
                        let skin = if s.shape == Shape::Star {
                            // For who has no body yet: a ball of its own.
                            plain = (Vec3::ZERO, ball_skin(&flies, s.cloud));
                            &plain.1
                        } else if s.shape == Shape::Inside {
                            plain = (Vec3::ZERO, cave_skin(s.cloud));
                            &plain.1
                        } else if p.skin.is_empty() {
                            plain = smoke::plain_body(flies.way, flies.up, flies.pace);
                            flies.feet = plain.0;
                            &plain.1
                        } else {
                            &p.skin
                        };
                        let wave = pushes(&waves, &place, p.lies, scale.size);
                        // It leaves none any more once it ends, and what is there lives its life: smoke is never gone at once.
                        let leaves = wave.is_none() && p.ending_s.is_none() && strong(age, (s.at_s, s.for_s, 0.0), &[]) > 0.0;
                        let [body, wisps] = &mut **run.smoke.get_or_insert_with(|| Box::new([smoke::Trail::default(), smoke::Trail::of_wisps()]));
                        body.step(dt * scale.speed * s.moves, s, &flies, skin, wave.as_ref(), leaves);
                        wisps.step(dt * scale.speed * s.moves, &s.of_wisps(), &flies, skin, wave.as_ref(), leaves);
                        run.bright = f32::from(u8::from(!body.is_empty() || !wisps.is_empty()));
                        run.flies = Some(flies);
                    }
                    Layer::Wave(w) => {
                        // It dies down over the last fifth of its time.
                        let want = if still { 0.0 } else { strong(age, (w.at_s, w.for_s, 0.0), &[1.0, 1.0, 1.0, 1.0, 1.0, 0.0]) * fade };
                        run.show(want, AS_IT_IS, does, unasked, &mut asks);
                    }
                    Layer::Look { at_s, for_s, rise_s, strength, .. } => {
                        let want = strong(age, (*at_s, *for_s, *rise_s), strength) * fade;
                        run.show(want, AS_IT_IS, does, unasked, &mut asks);
                    }
                    Layer::Sound { id, at_s } => {
                        if age >= *at_s && !run.begun {
                            run.begun = true;
                            sounds.push((p.id, id.clone(), place));
                        }
                    }
                    // What is in the air when it ends still falls: moving_water/ has its own clock.
                    Layer::Water { at_s, for_s, .. } => run.bright = if strong(age, (*at_s, *for_s, 0.0), &[]) > 0.0 && p.ending_s.is_none() { 1.0 } else { 0.0 },
                }
                unasked += run.unasked;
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
            let smokes = p.layers.iter().filter_map(|l| l.smoke.as_deref()).flatten().any(|t| !t.is_empty());
            let over = p.ending_s.is_some_and(|s| s > FADE_S) && !smokes;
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
            let (Some(effect), Some((turn, step))) = (self.live.get(&p.effect), frames.of(p.place.space, p.place.at)) else { continue };
            for (l, run) in effect.layers(still).iter().zip(&p.layers) {
                // A shaped smoke's stars are gathered into a few lights that go slowly along it: they shine on the bed, the wall and the floor.
                if let (Layer::Smoke(s), Some(both)) = (l, &run.smoke) {
                    let s = &s.as_drawn();
                    if s.shape != Shape::Trail && s.room_light > 0.0 {
                        for lamp in both[0].form.lamps(s).iter().filter(|l| l.bright > 0.0) {
                            let at = chest(&p.place, p.scale.size) + lamp.at * p.scale.size;
                            out.push(RoomLight::point(turn * at + step, s.star_color.into(), s.room_light * A_POWER * p.scale.light * lamp.bright, 6.0 * p.scale.size));
                        }
                    }
                }
                if let Layer::Light { from, color, power, reach_m, .. } = l {
                    // Only what is dark is left out: a thousandth of a light of a thousand is a sixth of a white
                    // wall, and the flash guard would not know that it went out.
                    if run.bright > 0.0 {
                        let at = p.place.at + p.place.turn() * (Vec3::from(*from) * p.scale.size);
                        out.push(RoomLight::point(turn * at + step, (*color).into(), power * A_POWER * p.scale.light * run.bright, reach_m * p.scale.size));
                    }
                }
            }
        }
        out
    }

    /// The look the effects put on the picture of somebody standing in one of them, and how much of it:
    /// `eye` is where theirs is in each frame, and `others` whether one happens to somebody else. The strongest, when
    /// there are several, and of two as strong the one that began last.
    pub fn look(&self, still: bool, others: impl Fn(PlayId) -> bool, eye: impl Fn(Space) -> Option<Vec3>) -> Option<(&str, f32)> {
        let mut most: Option<(&str, f32)> = None;
        for p in &self.playing {
            let (Some(effect), Some(eye)) = (self.live.get(&p.effect), eye(p.place.space)) else { continue };
            let from = eye - p.place.at;
            let up = p.place.up.normalize_or(Vec3::Y);
            let high = from.dot(up);
            for (l, run) in effect.layers(still).iter().zip(&p.layers) {
                let Layer::Look { look, within_m, own, .. } = l else { continue };
                if *own && others(p.id) {
                    continue;
                }
                // Inside its column, from its foot to well over a person's head.
                let inside = (0.0..=3.0 * p.scale.size).contains(&high) && (from - up * high).length() <= within_m * p.scale.size;
                if inside && run.bright > 0.0 && run.bright >= most.map_or(0.0, |m| m.1) {
                    most = Some((look, run.bright));
                }
            }
        }
        most
    }

    /// The surfaces, beams, trails and bends to draw now, in render space, seen from `eye`; `measured` is the one
    /// whose cost is being read.
    pub fn pieces(&self, still: bool, frames: &Frames, eye: Vec3, measured: Option<PlayId>) -> Pieces {
        let (mut out, waves) = (Pieces::default(), self.waves());
        out.suns(self.suns.instances(&*frames.home, still), eye);
        for p in &self.playing {
            let (Some(effect), Some((turn, step))) = (self.live.get(&p.effect), frames.of(p.place.space, p.place.at)) else { continue };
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
                        let (gone, filled) = if s.filled.is_empty() { (run.gone, 1.0) } else { (0.0, 1.0 - run.gone) };
                        let now = Now { strong: run.bright, light: p.scale.light, grown: run.grown, gone, filled, age_s: p.age_s, speed };
                        let hits: Vec<_> = p.hits.iter().map(|(at, ago, _)| (here(*at), *ago)).collect();
                        let at = here(own(s.from));
                        out.surface(s.form, Instance::of(s, at, turn * p.place.turn(), p.scale.size, now, &hits), at.distance(eye), mine);
                    }
                    Layer::Flames(f) => {
                        let at = here(own(f.from));
                        // Reduce motion slows its flames, as a calm fire's are.
                        let speed = if still { speed * 0.4 } else { speed };
                        let which = (p.id as u32).wrapping_mul(31).wrapping_add(i as u32);
                        out.flames(Burning::of(f, at, turn * p.place.turn(), p.scale.size, (run.bright, p.scale.light), p.age_s, speed, which), at.distance(eye), mine);
                    }
                    Layer::Beam(b) => {
                        let (from, to) = (here(own(b.from)), here(p.place.to.unwrap_or_else(|| own(b.to))));
                        let paint = Paint { width_m: b.width_m * p.scale.size, color: Vec3::from(b.color) * b.light * bright, covers: cover(b.covers, run.bright), beads: b.beads, beads_run: age * b.beads_speed * held(b.beads * b.beads_speed * speed) };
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
                        let paint = Paint { width_m: t.width_m * p.scale.size, color: Vec3::from(t.color) * t.light * bright, covers: cover(t.covers, run.bright), beads: 0.0, beads_run: 0.0 };
                        let points: Vec<_> = run.path.iter().map(|(at, ago)| (here(*at), 1.0 - ago / t.lasts_s.max(0.01), 1.0 - ago / t.lasts_s.max(0.01))).collect();
                        if let Some(head) = points.last() {
                            out.strip(&points, paint, head.0.distance(eye), mine);
                        }
                    }
                    Layer::Bend(b) => {
                        out.bends.push(Bent::of(b, here(own(b.from)), turn * p.place.turn() * Vec3::Y, p.scale.size * run.grown, bright, age));
                    }
                    Layer::Smoke(s) => {
                        let s = s.as_drawn();
                        let (Some(both), Some(flight)) = (&run.smoke, run.flies) else { continue };
                        let at = here(chest(&p.place, p.scale.size));
                        for (trail, look) in [(&both[0], s.clone()), (&both[1], s.of_wisps())] {
                            let wave = pushes(&waves, &p.place, p.lies, p.scale.size);
                            out.smokes.push(Smoke { trail: trail.clone(), look, flight, wave, at, turn, size: p.scale.size, away: at.distance(eye) });
                        }
                    }
                    Layer::Particles { .. } | Layer::Light { .. } | Layer::Look { .. } | Layer::Sound { .. } | Layer::Wave(_) | Layer::Water { .. } => {}
                }
            }
        }
        let most = self.most_smokes.unwrap_or(MOST_SMOKES);
        if out.smokes.len() > most {
            out.smokes.sort_by(|a, b| a.away.total_cmp(&b.away));
            out.smokes.truncate(most);
        }
        out
    }

    /// The fountains there are now, each where its foot stands in render space.
    pub fn waters(&self, still: bool, frames: &Frames) -> Vec<Water> {
        let mut out = Vec::new();
        for p in &self.playing {
            let (Some(effect), Some((turn, step))) = (self.live.get(&p.effect), frames.of(p.place.space, p.place.at)) else { continue };
            for (i, (l, run)) in effect.layers(still).iter().zip(&p.layers).enumerate() {
                let Layer::Water { fountain, from, runs, .. } = l else { continue };
                let at = p.place.at + p.place.turn() * (Vec3::from(*from) * p.scale.size);
                let into = Mat4::from_rotation_translation(turn * p.place.turn(), turn * at + step);
                out.push(Water { id: p.id << 4 | i as u64, fountain: fountain.clone(), size: p.scale.size, runs: *runs && run.bright > 0.0, into, space: p.place.space });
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
