//! LIGHTNING AND THUNDER IN A STORM (2026-12-23, docs/design/lightning.md; the numbers: data/weather/lightning.ron).
//!
//! While the weather is one that flashes ([`Tuning::storms`]) this decides when and where: a crooked channel through the
//! cloud, now and then with a bolt under it. What one frame of it looks like goes to `renderer/lightning.rs`; what it
//! sounds like is worked out from the same channel (`humanity_core::audio::thunder`) and is heard when sound has come
//! that far, three seconds for every kilometre.
//!
//! FLASHES ARE LIMITED (docs/design/visual-effects.md, the flash limit): every stroke asks the screen's one guard first,
//! as any effect does, and one that may not be seen is dark; its thunder comes all the same. With Reduce motion on the
//! cloud swells and fades slowly, and no bolt is drawn.
//!
//! It is only a picture and a sound, worked out on each computer for itself: nothing is hurt or set alight by it, and
//! nothing is saved or sent.

use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use humanity_core::audio::thunder::{self, Dice, Thunder};
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_systems::weather::Weather;
use serde::Deserialize;

use crate::engine::state::EngineState;
use crate::renderer::flash_guard::{self, Ask, Yes};
use crate::renderer::exposure::curve::LUX_PER_UNIT;
use crate::renderer::lightning::{Flash, Strip, NEAREST_M};

pub(crate) const FILE: &str = "weather/lightning.ron";

/// The sound whose volume and level thunder is played at (data/sounds.toml).
const SOUND: &str = "sfx.thunder";

/// Under this much air there is no storm, kPa: the Moon and Mars have none.
const AIR_KPA: f32 = 10.0;
/// Up here one is over the weather, metres (as its rain, frame_particles.rs).
const TOP_M: f32 = 4000.0;
/// So long before it arrives a thunder is worked out, seconds.
const WORK_S: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Storm {
    a_minute: f32,
    strikes: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Still {
    comes_s: f32,
    goes_s: f32,
    light: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cloud {
    free_m: f32,
    reaches_m: f32,
}

/// data/weather/lightning.ron, which says what each is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tuning {
    storms: BTreeMap<String, Storm>,
    away_m: (f32, f32),
    over_base_m: (f32, f32),
    channel_m: (f32, f32),
    base_m: f32,
    arms: (u32, u32),
    arm_light: f32,
    lumen_seconds: f32,
    comes_s: f32,
    goes_s: f32,
    again: f32,
    again_s: (f32, f32),
    again_light: f32,
    still: Still,
    at_most: f32,
    bolt_m: f32,
    cloud: Cloud,
    thunder: thunder::Sound,
}

impl Tuning {
    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, Self::parse).expect("the built-in data/weather/lightning.ron reads (its tests)")
    }

    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let t: Self = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let ranges = [("away_m", t.away_m), ("over_base_m", t.over_base_m), ("channel_m", t.channel_m), ("again_s", t.again_s)];
        if let Some((n, _)) = ranges.iter().find(|(_, r)| !(r.0 > 0.0 && r.1 >= r.0)) {
            return Err(format!("{n}: two numbers above 0, the smaller first"));
        }
        // Strokes nearer to each other than this would be more than the flash limit lets anybody see.
        if t.again_s.0 < 0.35 {
            return Err("again_s: 0.35 or more".into());
        }
        let above = [t.base_m, t.lumen_seconds, t.comes_s, t.goes_s, t.still.comes_s, t.still.goes_s, t.at_most, t.bolt_m, t.cloud.free_m, t.cloud.reaches_m, t.thunder.loudest_m];
        if above.iter().any(|v| !(*v > 0.0)) || t.arms.0 > t.arms.1 || t.arms.1 > 20 || t.storms.values().any(|s| !(0.0..=60.0).contains(&s.a_minute)) {
            return Err("every length, time and light above 0, at most 20 arms and 60 flashes a minute".into());
        }
        Ok(t)
    }

    /// The storm the weather is now, if it is one that flashes: its event's, or its own.
    fn storm(&self, w: &Weather) -> Option<Storm> {
        let own = format!("{:?}", w.condition).to_lowercase();
        self.storms.get(&w.event_id).or_else(|| self.storms.get(&own)).copied()
    }
}

/// One rush of light down a channel.
#[derive(Clone, Copy, Debug)]
struct Stroke {
    at_s: f32,
    comes_s: f32,
    goes_s: f32,
    /// Lumens times seconds, all of it.
    light: f32,
    /// What the flash guard said, once it was asked.
    seen: Option<Option<Yes>>,
}

impl Stroke {
    /// How many lumens it gives `age` seconds into the flash.
    fn lumens(&self, age: f32) -> f32 {
        let t = age - self.at_s;
        // It comes evenly and goes as a coal does; together they add up to its light.
        let whole = self.light / (0.5 * self.comes_s + self.goes_s);
        match t {
            t if t <= 0.0 => 0.0,
            t if t < self.comes_s => whole * t / self.comes_s,
            t => whole * (-(t - self.comes_s) / self.goes_s).exp(),
        }
    }

    fn over(&self, age: f32) -> bool {
        age > self.at_s + self.comes_s + 6.0 * self.goes_s
    }
}

/// A flash being seen. Its places are metres from the eye, along the picture's own axes: it is over in a second, and so
/// far off that it may go along with whoever sees it.
#[derive(Clone, Debug)]
struct Flashing {
    age_s: f32,
    strokes: Vec<Stroke>,
    /// The way through the cloud, and the bolt under it with its arms, the bolt first.
    channel: Vec<Vec3>,
    bolt: Vec<Vec<Vec3>>,
    /// Showcase: held at its brightest.
    held: bool,
}

/// Where the storm stands over whoever sees it.
#[derive(Clone, Copy, Debug)]
struct Here {
    up: Vec3,
    /// How far over the eye the clouds begin, metres.
    base_m: f32,
}

fn between(r: (f32, f32), dice: &mut Dice) -> f32 {
    r.0 + (r.1 - r.0) * dice.roll()
}

impl Flashing {
    /// One `away` metres off along `way` (level), with a bolt or without.
    fn new(t: &Tuning, here: Here, way: Vec3, away: f32, bolt: bool, still: bool, dice: &mut Dice) -> Self {
        let over = way * away;
        let base = here.up * here.base_m;
        let heart = over + base + here.up * between(t.over_base_m, dice);
        let along = Quat::from_axis_angle(here.up, std::f32::consts::TAU * dice.roll()) * way;
        let half = along * (between(t.channel_m, dice) * 0.5);
        let channel = thunder::channel(heart - half, heart + half, dice);
        let mut strips = Vec::new();
        if bolt {
            // It leaves the cloud over there and ends well under the ground, whose own depth cuts it off.
            let top = over + base + here.up * 80.0;
            let foot = over - here.up * 300.0 + here.up.any_orthonormal_vector() * (dice.round_nought() * 0.1 * here.base_m);
            let main = thunder::channel(top, foot, dice);
            for _ in 0..t.arms.0 + ((t.arms.1 - t.arms.0 + 1) as f32 * dice.roll()) as u32 {
                let from = main[((0.1 + 0.6 * dice.roll()) * (main.len() - 1) as f32) as usize];
                let down = here.base_m * (0.2 + 0.35 * dice.roll());
                let aside = Quat::from_axis_angle(here.up, std::f32::consts::TAU * dice.roll()) * here.up.any_orthonormal_vector();
                strips.push(thunder::channel(from, from - here.up * down + aside * (down * (0.4 + 0.7 * dice.roll())), dice));
            }
            strips.insert(0, main);
        }
        let stroke = |at_s, light| Stroke { at_s, comes_s: t.comes_s, goes_s: t.goes_s, light: t.lumen_seconds * light, seen: None };
        let strokes = if still {
            vec![Stroke { at_s: 0.0, comes_s: t.still.comes_s, goes_s: t.still.goes_s, light: t.lumen_seconds * t.still.light, seen: None }]
        } else if dice.roll() < t.again {
            vec![stroke(0.0, 1.0), stroke(between(t.again_s, dice), t.again_light)]
        } else {
            vec![stroke(0.0, 1.0)]
        };
        let bolt = strips.iter().map(|s| thunder::finer(s, dice)).collect();
        Self { age_s: 0.0, strokes, channel, bolt, held: false }
    }

    /// Let `dt` seconds go by. Every stroke that begins asks `guard`, and one that still comes up is counted on.
    fn step(&mut self, dt: f32, still: bool, guard: &mut dyn FnMut(Ask) -> Option<Yes>) {
        self.age_s += dt;
        for s in &mut self.strokes {
            if self.age_s <= s.at_s {
                continue;
            }
            match s.seen {
                None => s.seen = Some(guard(Ask::New { still })),
                Some(Some(yes)) if self.age_s < s.at_s + s.comes_s + dt => s.seen = Some(guard(Ask::GoesOn(yes))),
                _ => {}
            }
        }
    }

    fn lumens(&self) -> f32 {
        if self.held {
            return self.strokes[0].light / (0.5 * self.strokes[0].comes_s + self.strokes[0].goes_s);
        }
        self.strokes.iter().filter(|s| matches!(s.seen, Some(Some(_)))).map(|s| s.lumens(self.age_s)).sum()
    }

    fn over(&self) -> bool {
        !self.held && self.strokes.iter().all(|s| s.over(self.age_s))
    }

    /// What this frame draws of it, seen from `eye` with eyes used to `exposure`.
    fn now(&self, t: &Tuning, eye: Vec3, exposure: f32, still: bool) -> Option<Flash> {
        // Its light a metre off on a white page facing it, in the scene's units (over pi, as they are all told).
        let power = self.lumens() / (4.0 * std::f32::consts::PI * LUX_PER_UNIT * std::f32::consts::PI);
        if !(power > 0.0) {
            return None;
        }
        let bolt = self.bolt.first();
        let line = bolt.unwrap_or(&self.channel);
        let at = line[line.len() / 2];
        // Never more than the eye is spared.
        let page = power / at.length_squared().max(NEAREST_M * NEAREST_M) * exposure;
        let spared = (t.at_most / page.max(1.0e-9)).min(1.0);
        let long = |p: &[Vec3]| p.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        let whole = long(&self.channel) + bolt.map_or(0.0, |b| long(b));
        // A thread of light `bolt_m` wide that gives its share of the lumens along its length, all round.
        let thread = power * spared * 4.0 / (whole.max(1.0) * t.bolt_m);
        let strip = |i: usize, p: &Vec<Vec3>| Strip {
            points: p.iter().map(|q| eye + *q).collect(),
            width_m: t.bolt_m,
            light: thread * if i == 0 { 1.0 } else { t.arm_light },
        };
        Some(Flash {
            at: eye + at,
            power: power * spared,
            ends: [eye + self.channel[0], eye + self.channel[self.channel.len() - 1]],
            free_m: t.cloud.free_m,
            reaches_m: t.cloud.reaches_m,
            strips: if still { Vec::new() } else { self.bolt.iter().enumerate().map(|(i, p)| strip(i, p)).collect() },
        })
    }
}

/// Thunder on its way.
enum Coming {
    /// The channels, how long their sound takes, and how long it has been on its way, seconds.
    Far(Vec<Vec<Vec3>>, f32, f32),
    /// Being worked out, off the frame (a few milliseconds), for the way you face now; on its way so many seconds.
    Made(std::thread::JoinHandle<Option<Thunder>>, f32),
    /// To be heard in so many seconds.
    Heard(Vec<[f32; 2]>, f32),
}

/// What the developer's request `lightning` asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Pin {
    #[default]
    Auto,
    Off,
    /// One flash `.0` metres off, `.1` degrees to the right of where the camera looks, with a bolt (`.2`), held at its
    /// brightest (`.3`) or once with its thunder.
    One(f32, f32, bool, bool),
}

impl Pin {
    /// "auto", "off", or "bolt", "cloud", "hold bolt", "hold cloud" with metres and degrees after it.
    pub(crate) fn parse(text: &str) -> Self {
        let words: Vec<&str> = text.split([' ', ':']).filter(|w| !w.is_empty()).collect();
        let held = words.first() == Some(&"hold");
        let rest = &words[usize::from(held)..];
        let number = |i: usize, or: f32| rest.get(i).and_then(|w| w.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(or);
        match rest.first() {
            Some(&"off") => Self::Off,
            Some(&kind @ ("bolt" | "cloud")) => Self::One(number(1, 1500.0).clamp(100.0, 20_000.0), number(2, 0.0), kind == "bolt", held),
            _ => Self::Auto,
        }
    }
}

/// What the engine keeps of it.
pub(crate) struct Lightning {
    tuning: Option<Tuning>,
    dice: Dice,
    /// Until the next one, seconds; None with no storm.
    wait_s: Option<f32>,
    flash: Option<Flashing>,
    coming: Vec<Coming>,
    pin: Pin,
    /// The pin was just set.
    asked: bool,
}

impl Default for Lightning {
    fn default() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self { tuning: None, dice: Dice(seed), wait_s: None, flash: None, coming: Vec::new(), pin: Pin::Auto, asked: false }
    }
}

impl Lightning {
    /// The file was saved.
    pub(crate) fn reread(&mut self) {
        self.tuning = None;
    }

    pub(crate) fn ask(&mut self, pin: Pin) {
        (self.pin, self.asked) = (pin, true);
        self.flash = self.flash.take().filter(|f| !f.held);
    }

    /// Seconds until the next: they come as they like, so many a minute on average, and never two at once.
    fn next(a_minute: f32, dice: &mut Dice) -> f32 {
        1.5 + (60.0 / a_minute.max(1.0e-3) - 1.5).max(0.0) * -(1.0 - dice.roll()).max(1.0e-6).ln()
    }
}

/// How far over the eye the drawn clouds begin, metres; None with none drawn, or with the eye among them.
fn clouds_begin(state: &EngineState) -> Option<f32> {
    let f = state.gpu.as_ref()?.renderer.cloud_composite_frame.as_ref()?;
    let (eye, middle) = (state.camera.drawn_from().as_dvec3(), Vec3::from(f.center).as_dvec3());
    let over = f64::from(f.rb) * f64::from(f.planet_r) - eye.distance(middle);
    (200.0..20_000.0).contains(&over).then_some(over as f32)
}

/// Once a frame, before the world is drawn.
pub(crate) fn frame(state: &mut EngineState, dt: f32) {
    let still = state.gui_state.prefs.settings.reduce_motion;
    let pin = state.lightning.pin;
    let on = pin != Pin::Off && (state.gui_state.prefs.settings.lightning || pin != Pin::Auto);
    // (No reading is no weather: in flight between places there is no ground to be over.)
    let under = state.camera.surface_mode && state.gui_state.world.surface_altitude_m.is_some_and(|a| a < TOP_M);
    let mut l = std::mem::take(&mut state.lightning);
    let t = l.tuning.get_or_insert_with(Tuning::read).clone();
    let storm = (on && under).then_some(()).and_then(|()| {
        let w = state.data_store.get::<std::sync::Mutex<Weather>>("weather").and_then(|m| m.lock().ok())?;
        t.storm(&w).filter(|s| s.a_minute > 0.0 && w.pressure_kpa_at_player > AIR_KPA)
    });
    if (storm.is_some() || l.flash.is_some()) && l.wait_s.is_none() {
        gpu!(state).renderer.expect_lightning();
    }
    if !on {
        l.flash = None;
        l.coming.clear();
    }
    let mut begins = None;
    let up = state.camera.up.normalize_or(Vec3::Y);
    if let (Pin::One(away, right, bolt, held), true, true) = (pin, under, l.asked) {
        l.asked = false;
        let ahead = state.camera.forward();
        let level = (ahead - up * ahead.dot(up)).normalize_or(up.any_orthonormal_vector());
        begins = Some((Quat::from_axis_angle(up, -right.to_radians()) * level, away, bolt, held));
    }
    l.wait_s = storm.map(|s| {
        let left = l.wait_s.unwrap_or_else(|| Lightning::next(s.a_minute, &mut l.dice)) - dt;
        if left > 0.0 || l.flash.is_some() || pin != Pin::Auto {
            return left.max(0.0);
        }
        // Every square kilometre as many: so many more far off than near.
        let r = (t.away_m.0 * t.away_m.0, t.away_m.1 * t.away_m.1);
        let away = between(r, &mut l.dice).sqrt();
        let way = Quat::from_axis_angle(up, std::f32::consts::TAU * l.dice.roll()) * up.any_orthonormal_vector();
        begins = Some((way, away, l.dice.roll() < s.strikes, false));
        Lightning::next(s.a_minute, &mut l.dice)
    });
    if let Some((way, away, bolt, held)) = begins {
        let here = Here { up, base_m: clouds_begin(state).unwrap_or(t.base_m) };
        let mut f = Flashing::new(&t, here, way, away, bolt, still, &mut l.dice);
        f.held = held;
        if !held {
            let all = [vec![f.channel.clone()], f.bolt.clone()].concat();
            let takes_s = thunder::nearest(&all) / thunder::SOUND_MPS;
            l.coming.push(Coming::Far(all, takes_s, 0.0));
        }
        log::info!("[Lightning] {away:.0} m off, {}{}", if bolt { "down to the ground" } else { "in the cloud" }, if held { ", held" } else { "" });
        l.flash = Some(f);
    }
    if let Some(f) = &mut l.flash {
        f.step(dt, still, &mut flash_guard::may);
    }
    l.flash = l.flash.take().filter(|f| !f.over());
    let now = l.flash.as_ref().and_then(|f| f.now(&t, state.camera.drawn_from(), state.camera.exposure, still));
    gpu!(state).renderer.lightning.now = now;
    let mut heard = Vec::new();
    let (right, sound) = (state.camera.right(), t.thunder);
    l.coming = std::mem::take(&mut l.coming).into_iter().filter_map(|c| match c {
        Coming::Far(all, takes_s, s) if s + WORK_S < takes_s => Some(Coming::Far(all, takes_s, s + dt)),
        Coming::Far(all, _, s) => Some(Coming::Made(std::thread::spawn(move || thunder::thunder(&all, right, &sound)), s + dt)),
        Coming::Made(work, s) if !work.is_finished() => Some(Coming::Made(work, s + dt)),
        Coming::Made(work, s) => work.join().ok().flatten().map(|t| Coming::Heard(t.samples, t.starts_s - s - dt)),
        Coming::Heard(samples, s) if s <= 0.0 => {
            heard.push(samples);
            None
        }
        Coming::Heard(samples, s) => Some(Coming::Heard(samples, s - dt)),
    }).collect();
    state.lightning = l;
    for samples in heard {
        crate::engine::sfx::play_made(state, SOUND, samples, thunder::RATE);
    }
}

#[cfg(test)]
#[path = "lightning_tests.rs"]
mod tests;
