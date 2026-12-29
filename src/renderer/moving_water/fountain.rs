//! What a fountain is made of (`data/water/fountains.ron`) and what of it plays when (2026-12-24,
//! docs/design/water-effects.md). No graphics here: from the clock alone it says which stored pieces are in the
//! air, how old each is and where it stands, and what falls on the pool.
//!
//! A JET is a row of stretches, each a stored piece of a jet that comes apart as it flies, one after the other for
//! as long as the spout runs. Where they land, a splash plays: the parts of one long landing, each 0.3 s of what
//! it throws up, in an order drawn by chance. No piece follows itself, and each is turned some way of its own.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use glam::{Quat, Vec2, Vec3};
use serde::Deserialize;

use humanity_core::uses::Uses;

use super::basin::Basin;
use super::flight::Fall;
use super::pieces::{Piece, Pieces};

/// The file, under the data folder.
pub const FILE: &str = "water/fountains.ron";

/// Three metres, sideways, up, ahead.
type Three = (f32, f32, f32);

/// The water stands here.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoolDef {
    /// Its edge, corner after corner (x, z), metres from the fountain's foot.
    pub outline: Vec<(f32, f32)>,
    /// How high its bottom and its water stand over that foot, metres.
    pub bottom_m: f32,
    pub level_m: f32,
    /// What the Pool tool found there, instead of an outline.
    #[serde(skip)]
    pub found: Option<Found>,
}

/// The ground round a pool as it was seen, and which of its cells are under water.
#[derive(Clone, Debug)]
pub struct Found {
    pub ground: Arc<Basin>,
    wet: Arc<[bool]>,
}

impl PartialEq for Found {
    fn eq(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.ground, &o.ground) && (Arc::ptr_eq(&self.wet, &o.wet) || self.wet == o.wet)
    }
}

/// Water comes out here.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spout {
    pub at: Three,
    /// Which way it points; only its direction counts.
    pub way: Three,
    pub speed_m_s: f32,
    pub wide_m: f32,
    #[serde(default = "open")]
    pub on: bool,
    /// The pieces it is played from: the jet's stretches, the splash where it begins to land, the parts of the landing, and
    /// the drops round it. A name, or the front of several.
    pub jets: Vec<String>,
    pub begins: Vec<String>,
    pub lands: Vec<String>,
    pub drops: Vec<String>,
    /// How many of those drops fall a second, and how far off the landing.
    pub drops_a_second: f32,
    pub drops_within_m: f32,
}

fn open() -> bool {
    true
}

/// What is thrown past the pool wets the stone round it, spot by spot, and that dries again.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wets {
    /// What a spot looks like: a kind of data/marks/kinds.ron.
    pub mark: String,
    /// How many drops each spout's landing throws a second, and how far off they fall: two thirds of them within this.
    pub drops_a_second: f32,
    pub spread_m: f32,
    /// How wide the rim round the pool is, and how high it stands over the fountain's foot. Past it is the floor.
    pub rim_wide_m: f32,
    pub rim_high_m: f32,
    pub dry_s: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub pool: Option<PoolDef>,
    pub spouts: Vec<Spout>,
    #[serde(default)]
    pub wets: Option<Wets>,
}

/// What a Spout that a person puts somewhere plays (the Pool and Spout tools), and how it wets what is round it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Made {
    pub jets: Vec<String>,
    pub begins: Vec<String>,
    pub lands: Vec<String>,
    pub drops: Vec<String>,
    /// For a jet as strong as the town square's, as every number here: a weaker one has fewer, and nearer.
    pub drops_a_second: f32,
    pub drops_within_m: f32,
    pub wets: Wets,
}

/// The town square's jet: 2.5 cm wide at 9.92 m/s. What a jet throws about goes by its water and its speed beside that.
const TOWN: (f32, f32) = (0.025, 9.92);

/// How strong a jet is beside the town square's: its water a second times its speed squared.
pub fn strength(wide_m: f32, speed_m_s: f32) -> f32 {
    (wide_m / TOWN.0).powi(2) * (speed_m_s / TOWN.1).powi(3)
}

impl Made {
    /// The spout itself. `at` in its fountain's own metres, as every place here.
    pub fn spout(&self, at: Vec3, leaves: Vec3, wide_m: f32, on: bool) -> Spout {
        let speed_m_s = leaves.length().max(0.05);
        let part = strength(wide_m, speed_m_s).sqrt().min(2.0);
        Spout {
            at: at.into(),
            way: (leaves / speed_m_s).into(),
            speed_m_s,
            wide_m,
            on,
            jets: self.jets.clone(),
            begins: self.begins.clone(),
            lands: self.lands.clone(),
            drops: self.drops.clone(),
            drops_a_second: self.drops_a_second * part,
            drops_within_m: self.drops_within_m * (speed_m_s / TOWN.1).powi(2).min(2.0),
        }
    }

    /// What the strongest of these spouts wets.
    pub fn wets(&self, spouts: &[Spout]) -> Option<Wets> {
        let most = spouts.iter().filter(|s| s.on).max_by(|a, b| a.speed_m_s.total_cmp(&b.speed_m_s))?;
        let mut w = self.wets.clone();
        w.drops_a_second = (w.drops_a_second * strength(most.wide_m, most.speed_m_s).sqrt()).max(0.1);
        w.spread_m *= (most.speed_m_s / TOWN.1).powi(2).min(2.0);
        Some(w)
    }
}

/// How thrown water falls and lands: livelier than life, or as it would be.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Falls {
    pub shutter_s: f32,
    /// How much of what goes over the top falls as thin skins that tear (21-apart.wgsl), 0 to 1, and how fast half such a skin's
    /// width grows, metres a second.
    pub skins: f32,
    pub skin_m: f32,
    /// How high the splash goes where it lands, times its true height.
    pub splash: f32,
}

/// How moving water is shown, wherever it is.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// Which of the two sets of numbers is drawn.
    #[serde(default)]
    pub uses: Uses,
    pub show: Falls,
    pub real: Falls,
    pub skin_near: f32,
    pub lump: f32,
    pub air: f32,
    pub rough: f32,
    pub white_jet: f32,
    pub white_splash: f32,
    pub press: f32,
    pub ripples_last_s: f32,
    pub drag: f32,
    pub foam: f32,
    pub foam_lasts_s: f32,
    pub net: f32,
    pub mirror_steps: u32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fountains {
    pub sound: humanity_core::audio::falling_water::Sound,
    pub look: Look,
    pub made: Made,
    pub setups: BTreeMap<String, Setup>,
}

impl Look {
    /// The set that is drawn.
    pub fn now(&self) -> &Falls {
        match self.uses {
            Uses::Show => &self.show,
            Uses::Real => &self.real,
        }
    }
}

impl Fountains {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let f: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        f.sound.check()?;
        let l = &f.look;
        let numbers = [l.skin_near, l.lump, l.air, l.rough, l.white_jet, l.white_splash, l.press, l.ripples_last_s, l.drag, l.foam, l.foam_lasts_s, l.net];
        if let Some(n) = numbers.iter().find(|n| !(0.0..=1000.0).contains(*n)) {
            return Err(format!("look: {n} is not a number it can have (0 to 1000)"));
        }
        for (name, f) in [("show", &l.show), ("real", &l.real)] {
            if !(0.0..=0.1).contains(&f.shutter_s) || !(0.0..=1.0).contains(&f.skins) {
                return Err(format!("look, {name}: the shutter is open 0 to 0.1 seconds, and 0 to 1 of the water falls as skins"));
            }
            if !(0.0..=1.0).contains(&f.skin_m) || !(0.3..=2.0).contains(&f.splash) {
                return Err(format!("look, {name}: a skin grows 0 to 1 metre a second, and a splash is 0.3 to 2 times as high as a true one"));
            }
        }
        if l.mirror_steps > 64 || l.ripples_last_s < 0.05 || l.foam_lasts_s < 0.05 {
            return Err("look: at most 64 mirror_steps, and ripples and foam last 0.05 s or more".into());
        }
        f.made.wets.check("made")?;
        if !(0.0..=200.0).contains(&f.made.drops_a_second) || !(0.0..=20.0).contains(&f.made.drops_within_m) {
            return Err("made: 0 to 200 drops_a_second, within 0 to 20 metres".into());
        }
        for (name, s) in &f.setups {
            if let Some(p) = &s.pool {
                if p.outline.len() < 3 {
                    return Err(format!("{name}: a pool's outline has three corners or more"));
                }
                if p.outline.iter().any(|c| !(c.0.abs() <= 100.0 && c.1.abs() <= 100.0)) {
                    return Err(format!("{name}: a pool reaches 100 metres from its fountain's foot at most"));
                }
                if !(p.bottom_m < p.level_m && p.level_m - p.bottom_m <= 20.0 && p.bottom_m.abs() <= 100.0) {
                    return Err(format!("{name}: a pool's level_m is over its bottom_m, by 20 metres at most"));
                }
            }
            s.wets.iter().try_for_each(|w| w.check(name))?;
            for s in &s.spouts {
                let numbers = [s.at.0, s.at.1, s.at.2, s.way.0, s.way.1, s.way.2];
                if numbers.iter().any(|n| !(n.abs() <= 100.0)) || Vec3::from(s.way).length() < 0.01 {
                    return Err(format!("{name}: a spout is 100 metres off at most, and points somewhere"));
                }
                if !(0.1..=60.0).contains(&s.speed_m_s) || !(0.002..=0.5).contains(&s.wide_m) {
                    return Err(format!("{name}: a spout throws at 0.1 to 60 metres a second, and is 0.002 to 0.5 metres wide"));
                }
                if !(0.0..=200.0).contains(&s.drops_a_second) || !(0.0..=20.0).contains(&s.drops_within_m) {
                    return Err(format!("{name}: 0 to 200 drops_a_second, within 0 to 20 metres"));
                }
            }
        }
        Ok(f)
    }
}

/// Numbers by chance, the same ones for the same seed (xorshift, Marsaglia 2003).
#[derive(Clone, Debug)]
pub(super) struct Chance(u32);

impl Chance {
    pub(super) fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// 0 to 1.
    pub(super) fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    /// Round 0, two thirds of them within 1.
    pub(super) fn bell(&mut self) -> f32 {
        (-2.0 * (1.0 - self.next()).max(1e-9).ln()).sqrt() * (std::f32::consts::TAU * self.next()).cos()
    }
}

/// One stored piece in the air.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Playing {
    pub piece: Piece,
    /// When it began, on the fountain's clock: a jet's stretch, when its middle leaves the nozzle.
    pub born: f64,
    pub at: Vec3,
    /// How it leaves the nozzle; zero for a splash.
    pub leaves: Vec3,
    pub turn: Quat,
    /// Its lengths and its clock, times this.
    pub big: f32,
    pub quick: f32,
    pub white: f32,
    /// How long it is shown, seconds.
    pub shown_s: f32,
}

impl Playing {
    /// A number of its own for as long as it plays, for what goes by chance in it: 0 for a splash.
    pub(super) fn own(&self) -> u32 {
        if self.leaves == Vec3::ZERO {
            return 0;
        }
        ((self.born * 4096.0) as u64 as u32).wrapping_mul(0x9E37_79B1) >> 8 | 1
    }
}

/// Something presses on the pool: how many metres of water's weight on a round patch, for the time that was asked
/// about, or how many metres of water it drags along.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Press {
    /// Where, metres from the fountain's foot, and how wide it is.
    pub x: f32,
    pub z: f32,
    pub wide_m: f32,
    pub head_m: f32,
    /// How much foam it makes a second.
    pub foam: f32,
}

/// A wet spot beside the pool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    pub born: f64,
    pub seed: u16,
}

/// How far a point lies outside a closed outline, metres; 0 within it.
fn past(outline: &[(f32, f32)], x: f32, z: f32) -> f32 {
    if super::pool::inside(outline, x, z) {
        return 0.0;
    }
    let p = Vec2::new(x, z);
    let edges = outline.iter().zip(outline.iter().cycle().skip(1));
    let far = edges.map(|(a, b)| {
        let (a, along) = (Vec2::from(*a), Vec2::from(*b) - Vec2::from(*a));
        let part = ((p - a).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
        p.distance(a + along * part)
    });
    far.fold(f32::MAX, f32::min)
}

impl PoolDef {
    /// The water that stands `level_m` high on that ground.
    pub fn on(ground: Arc<Basin>, level_m: f32) -> Self {
        let wet = ground.wet(level_m).into();
        Self { outline: Vec::new(), bottom_m: level_m - ground.deepest(level_m), level_m, found: Some(Found { ground, wet }) }
    }

    /// Whether the water's face reaches to a point.
    pub fn holds(&self, x: f32, z: f32) -> bool {
        match &self.found {
            Some(f) => f.ground.is_wet(x, z, &f.wet),
            None => super::pool::inside(&self.outline, x, z),
        }
    }

    /// The box round its water, each way.
    pub(super) fn span(&self) -> [(f32, f32); 2] {
        if let Some(s) = self.found.as_ref().and_then(|f| f.ground.span(self.level_m)) {
            return s;
        }
        let of = |by: fn(f32, f32) -> f32, from: f32| self.outline.iter().fold((from, from), |b, c| (by(b.0, c.0), by(b.1, c.1)));
        [of(f32::min, f32::MAX), of(f32::max, f32::MIN)]
    }

    /// The stone at a point beside the water, and how high it is; None in the water. `rim`: how wide and how high the rim
    /// round an outline is.
    fn stone(&self, x: f32, z: f32, rim: (f32, f32)) -> Option<f32> {
        if let Some(f) = &self.found {
            return f.ground.dry_at(x, z, &f.wet);
        }
        let past = past(&self.outline, x, z);
        (past > 0.0).then_some(if past <= rim.0 { rim.1 } else { 0.0 })
    }
}

impl Wets {
    fn check(&self, name: &str) -> Result<(), String> {
        let lengths = [self.spread_m, self.rim_wide_m, self.rim_high_m];
        if lengths.iter().any(|n| !(0.0..=20.0).contains(n)) || !(0.1..=500.0).contains(&self.drops_a_second) || !(0.0..=600.0).contains(&self.dry_s) {
            return Err(format!("{name}: wets has 0.1 to 500 drops_a_second, lengths of 0 to 20 metres and is dry within 600 seconds"));
        }
        Ok(())
    }

    /// The spots of what lands at `foot` between two moments.
    fn fall(&self, spots: &mut VecDeque<Spot>, chance: &mut Chance, pool: Option<&PoolDef>, foot: Vec3, from: f64, to: f64) {
        let mut waits = |by: f32| -(1.0 - chance.next()).max(1e-6).ln() * by;
        let mut born = from + f64::from(waits(1.0 / self.drops_a_second));
        while born < to {
            let (off, turn) = (waits(self.spread_m), waits(100.0));
            let (x, z) = (foot.x + off * turn.cos(), foot.z + off * turn.sin());
            let stone = pool.map_or(Some(0.0), |p| p.stone(x, z, (self.rim_wide_m, self.rim_high_m)));
            if let Some(y) = stone {
                spots.push_back(Spot { at: Vec3::new(x, y, z), born, seed: (waits(1.0e4) as u32 % 65_536) as u16 });
            }
            born += f64::from(waits(1.0 / self.drops_a_second));
        }
    }
}

/// What a spout is at.
#[derive(Clone, Debug, Default)]
struct Stream {
    /// When the next stretch's middle leaves.
    next: f64,
    /// The water lands from this moment to that one.
    lands: Option<(f64, f64)>,
    /// When the landing's next part and the next drop begin.
    part: f64,
    drop: f64,
    /// What played last, of each kind.
    last: [usize; 4],
}

/// The fountain, as its clock goes.
pub(super) struct Playback {
    pub clock: f64,
    streams: Vec<Stream>,
    pub playing: Vec<Playing>,
    /// The wet spots beside it, the oldest first.
    pub spots: VecDeque<Spot>,
    chance: Chance,
}

/// One of `n` by chance, not the one of last time.
fn another(chance: &mut Chance, n: usize, last: &mut usize) -> usize {
    let mut i = ((chance.next() * n as f32) as usize).min(n - 1);
    if n > 1 && i == *last {
        i = (i + 1) % n;
    }
    *last = i;
    i
}

/// How long water flies at most before it is given up, seconds.
const FLIES_S: f32 = 12.0;

impl Playback {
    pub(super) fn new(seed: u32) -> Self {
        Self { clock: 0.0, streams: Vec::new(), playing: Vec::new(), spots: VecDeque::new(), chance: Chance::new(seed) }
    }

    /// As if it had run for a long time: the stone round it is wet already.
    pub(super) fn soak(&mut self, setup: &Setup, fall: &Fall) {
        let Some(w) = &setup.wets else { return };
        let level = setup.pool.as_ref().map_or(0.0, |p| p.level_m);
        for s in setup.spouts.iter().filter(|s| s.on) {
            let (at, leaves) = (Vec3::from(s.at), Vec3::from(s.way).normalize_or(Vec3::Y) * s.speed_m_s);
            if let Some(f) = fall.lands(at, leaves, level, FLIES_S) {
                w.fall(&mut self.spots, &mut self.chance, setup.pool.as_ref(), fall.flies(at, leaves, f).0, self.clock - f64::from(w.dry_s), self.clock);
            }
        }
        self.spots.make_contiguous().sort_by(|a, b| a.born.total_cmp(&b.born));
    }

    /// Go on by `dt`. `runs`: the spouts are open. Gives back what falls on the pool meanwhile, spread over that time.
    pub(super) fn step(&mut self, dt: f32, runs: bool, setup: &Setup, look: &Look, fall: &Fall, all: &Pieces) -> Vec<Press> {
        let (from, to) = (self.clock, self.clock + f64::from(dt));
        self.clock = to;
        self.streams.resize_with(setup.spouts.len(), Stream::default);
        let mut presses = Vec::new();
        let level = setup.pool.as_ref().map_or(0.0, |p| p.level_m);
        for (s, spout) in self.streams.iter_mut().zip(&setup.spouts) {
            let named = |names: &[String]| -> Vec<Piece> { all.meant(names).iter().map(|n| all.named[n]).collect() };
            let (jets, begins, lands, drops) = (named(&spout.jets), named(&spout.begins), named(&spout.lands), named(&spout.drops));
            let (at, leaves) = (Vec3::from(spout.at), Vec3::from(spout.way).normalize_or(Vec3::Y) * spout.speed_m_s);
            let flies = fall.lands(at, leaves, level, FLIES_S);
            let (chance, playing, spots) = (&mut self.chance, &mut self.playing, &mut self.spots);
            // ── The jet: stretch after stretch ──
            if let Some(first) = jets.first() {
                let big = spout.wide_m / first.size_m;
                let every = f64::from((first.tall_m * big / spout.speed_m_s).max(0.004));
                let runs = runs && spout.on;
                if !runs || s.next < from - 1.0 {
                    s.next = s.next.max(to + every * 0.5);
                }
                while runs && s.next - every * 0.5 <= to {
                    let piece = jets[another(chance, jets.len(), &mut s.last[0])];
                    let roll = Quat::from_rotation_arc(Vec3::Y, leaves / spout.speed_m_s) * Quat::from_rotation_y(chance.next() * std::f32::consts::TAU);
                    let shown_s = flies.unwrap_or(FLIES_S) + every as f32;
                    // Its turning is a part of its speed: twice as fast, it comes apart in half the time.
                    let quick = spout.speed_m_s / JET_M_S / big;
                    playing.push(Playing { piece, born: s.next, at, leaves, turn: roll, big, quick, white: look.white_jet, shown_s });
                    if let Some(f) = flies {
                        let (first, last) = (s.next - every * 0.5 + f64::from(f), s.next + every * 0.5 + f64::from(f));
                        s.lands = Some((s.lands.map_or(first, |l| l.0), last));
                    }
                    s.next += every;
                }
            }
            // ── Where it lands ──
            let (Some((begin, end)), Some(f)) = (s.lands, flies) else { continue };
            let (foot, hits) = fall.flies(at, leaves, f);
            let fast = hits.length();
            // A splash twice as fast goes four times as high and takes twice as long (Froude). A thin jet's is lower than a
            // thick one's: what it throws up is slowed by the water sooner.
            let thick = (spout.wide_m / TOWN.0).powf(0.25);
            let splash = |p: Piece, born: f64, at: Vec3, fast: f32, turn: f32, white: f32| {
                let q = if p.speed_m_s > 0.0 { (fast / p.speed_m_s * thick).clamp(0.3, 1.6) } else { 1.0 } * look.now().splash.sqrt();
                Playing { piece: p, born, at, leaves: Vec3::ZERO, turn: Quat::from_rotation_y(turn), big: q * q, quick: 1.0 / q, white, shown_s: p.lasts_s * q }
            };
            if s.part < begin {
                (s.part, s.drop) = (begin, begin);
                if begin <= to && !begins.is_empty() {
                    let p = begins[another(chance, begins.len(), &mut s.last[1])];
                    playing.push(splash(p, begin, foot, fast, chance.next() * std::f32::consts::TAU, look.white_splash));
                } else if begin > to {
                    (s.part, s.drop) = (0.0, 0.0);
                }
            }
            while begin <= to && !lands.is_empty() && s.part <= to && s.part < end {
                let p = splash(lands[another(chance, lands.len(), &mut s.last[2])], s.part, foot, fast, chance.next() * std::f32::consts::TAU, look.white_splash);
                s.part += f64::from(p.piece.every_s / p.quick).max(0.02);
                playing.push(p);
            }
            while begin <= to && !drops.is_empty() && spout.drops_a_second > 0.0 && s.drop <= to && s.drop < end + 0.4 {
                let (a, off) = (chance.next() * std::f32::consts::TAU, spout.drops_within_m * chance.next().sqrt());
                let p = drops[another(chance, drops.len(), &mut s.last[3])];
                let at = foot + Vec3::new(a.cos(), 0.0, a.sin()) * off;
                playing.push(splash(p, s.drop, at, p.speed_m_s * (0.7 + 0.5 * chance.next()), a * 7.0, look.white_splash * 0.3));
                // Of the lump that made it, which the piece itself does not hold.
                presses.push(blow(at, p.size_m, p.size_m.powi(3) * 0.52 * 1000.0, p.speed_m_s, dt, fall.pull, 1.0, 0.0));
                s.drop += f64::from(-(1.0 - chance.next()).max(1e-6).ln() / spout.drops_a_second);
            }
            // What lands presses the pool down: lump after lump, as it came apart.
            let lit = (to.min(end) - from.max(begin)).max(0.0) as f32;
            let kilos = std::f32::consts::FRAC_PI_4 * spout.wide_m * spout.wide_m * spout.speed_m_s * 1000.0 * lit;
            if kilos > 0.0 {
                let lumps = ((lit * LUMPS_A_SECOND).ceil() as usize).clamp(1, 12);
                for _ in 0..lumps {
                    let off = Vec3::new(chance.bell(), 0.0, chance.bell()) * (1.6 * spout.wide_m);
                    let m = kilos / lumps as f32 * (0.4 + 1.2 * chance.next());
                    presses.push(blow(foot + off, 2.4 * spout.wide_m, m, fast, dt, fall.pull, look.press, look.foam));
                }
            }
            if let Some(w) = &setup.wets {
                w.fall(spots, chance, setup.pool.as_ref(), foot, from.max(begin), to.min(end));
            }
            if to > end + 0.4 {
                s.lands = None;
            }
        }
        let dry_s = setup.wets.as_ref().map_or(0.0, |w| f64::from(w.dry_s));
        while self.spots.front().is_some_and(|s| self.clock - s.born > dry_s) {
            self.spots.pop_front();
        }
        let clock = self.clock;
        self.playing.retain(|p| clock - p.born < f64::from(p.shown_s) + 0.05);
        presses
    }
}

/// How fast the jets of the stored stretches go: their turning is that of a jet this fast (scripts/water/pieces.json).
const JET_M_S: f32 = 9.9;
/// How many lumps a jet lands in, a second.
const LUMPS_A_SECOND: f32 = 200.0;

/// What `kilos` of water that come in at `fast` within `dt` weigh on a patch `wide` metres across.
fn blow(at: Vec3, wide: f32, kilos: f32, fast: f32, dt: f32, pull: f32, part: f32, foam: f32) -> Press {
    let wide_m = 0.5 * wide.max(0.01);
    let head_m = part * kilos * fast / (1000.0 * pull.max(0.5) * std::f32::consts::TAU * wide_m * wide_m * dt.max(1e-4));
    Press { x: at.x, z: at.z, wide_m, head_m: head_m.min(4.0), foam: foam * kilos / dt.max(1e-4) }
}

impl Setup {
    /// How high what holds the pool stands over its still water.
    pub(super) fn rim_m(&self) -> f32 {
        let Some(p) = &self.pool else { return 0.0 };
        let high = match (&p.found, &self.wets) {
            (Some(f), _) => f.ground.brim(p.level_m),
            (None, Some(w)) => w.rim_high_m,
            _ => p.level_m,
        };
        (high - p.level_m).max(0.0)
    }

    /// The same fountain `size` times as large in everything one can measure on it: its water goes `size` times as
    /// high, so it leaves faster only by the root of that.
    pub fn sized(&self, size: f32) -> Self {
        let mut s = self.clone();
        if let Some(p) = &mut s.pool {
            p.outline.iter_mut().for_each(|c| *c = (c.0 * size, c.1 * size));
            (p.bottom_m, p.level_m) = (p.bottom_m * size, p.level_m * size);
        }
        for j in &mut s.spouts {
            j.at = (j.at.0 * size, j.at.1 * size, j.at.2 * size);
            (j.wide_m, j.drops_within_m, j.speed_m_s) = (j.wide_m * size, j.drops_within_m * size, j.speed_m_s * size.sqrt());
        }
        if let Some(w) = &mut s.wets {
            (w.spread_m, w.rim_wide_m, w.rim_high_m) = (w.spread_m * size, w.rim_wide_m * size, w.rim_high_m * size);
        }
        s
    }
}

#[cfg(test)]
#[path = "fountain_tests.rs"]
mod tests;
