//! THE LINES ON THE SIDEWALKS COME ALIVE (2026-12-26, docs/design/surface-marks.md, "Living lines"; the operator: "I'd love to see
//! real trains as tiny versions on that tiny track in game. They don't need physics. They're holograms."): the line to the tram is a
//! real little railroad, with small steam trains that run to the stop. What lives on the other four is in engine/living_strips.rs, and
//! the glass over the avenues in engine/living_strings.rs.
//!
//! data/marks/living.ron says what the trains and the track are made of (engine/miniatures.rs), how many there are and how fast they
//! go; engine/way_tracks.rs says where the track lies. The ship's clock and the metres left to the door say where each car is this
//! moment, so nothing is kept, saved or sent, and everybody aboard sees the same train.
//!
//! They ride the frame's list of copies (renderer/copies.rs), so the same light falls on their brass as on everything else. Their
//! steam is an effect of its own (data/effects/little_steam.ron), one for each of the nearest engines.
//!
//! BUDGET (stated before it was built) with all five in view: 280 draws, under 3,000,000 triangles, 0.5 ms of processor time and 1.0 ms
//! of graphics time; 5 MB of meshes; nothing sent, saved or kept across runs. Beyond that the flat lines stay.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{DVec3, Mat3, Quat, Vec3};
use humanity_ship::floor::Pose;
use humanity_ship::street_lamps::{Across, StreetLamps};
use serde::Deserialize;

use super::living_strings::{frame, Cast, Hung, Strings, WIRE_M};
use super::living_strips::{going, standing, swung, How, Put, Strip, Thing, CM};
use super::miniatures::{shapes, Axis, Part, Shape, Shapes};
use super::way_lines::{Look, Name, Net, Ways};
use super::way_tracks::{Left, Spot, Stretch, Tracks};
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::effect_player::{EffectPlayer, Place, PlayId};
use crate::renderer::mesh::Mesh;
use crate::renderer::{light, Renderer};

/// The file, under data/.
pub(super) const FILE: &str = "marks/living.ron";

/// What a part is painted with: its color, how much of a metal it is, how rough, and how brightly it glows after dark, nits.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finish {
    pub color: [f32; 3],
    #[serde(default)]
    pub metal: f32,
    pub rough: f32,
    #[serde(default)]
    pub glows: f32,
    /// By day, when that is not the same: brighter for what is to be seen beside daylight, nothing for a lit window.
    #[serde(default)]
    pub by_day: Option<f32>,
}

impl Finish {
    /// How brightly it glows when the streets' lamps are up so far, 0 to 1.
    fn shines(&self, lit: f32) -> f32 {
        let day = self.by_day.unwrap_or(self.glows);
        day + (self.glows - day) * lit
    }
}

/// A pair of wheels on their axle: how far ahead of the car's middle it stands, how large a wheel is and how far from the car's middle.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wheels {
    pub z: f32,
    pub radius: f32,
    pub x: f32,
    pub wide: f32,
    pub spokes: u32,
    /// What the tires are painted with, and the spokes.
    pub of: String,
    pub with: String,
    /// How far from its middle a wheel's rod is held, metres; 0: it has none.
    #[serde(default)]
    pub crank: f32,
}

/// What moves an engine's wheels, on both sides.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rods {
    pub of: String,
    /// How far from the engine's middle they are, and how thick.
    pub x: f32,
    pub thick: f32,
    /// The first and the last of the wheels that are joined, by their places in `wheels`.
    pub joins: (usize, usize),
    /// The wheel the piston drives, how long the rod to it is, how high the cylinder's middle, and how long the piston's own rod.
    pub drives: usize,
    pub long: f32,
    pub height: f32,
    pub piston: f32,
}

/// An engine or a car, in the metres of a real one, from the top of the rails up.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Car {
    /// From coupling to coupling, and where its two trucks turn, ahead of its middle and behind.
    pub long: f32,
    pub trucks: (f32, f32),
    pub parts: Vec<Part>,
    pub wheels: Vec<Wheels>,
    #[serde(default)]
    pub rods: Option<Rods>,
    /// The effect that is played on it (data/effects/), for its steam.
    #[serde(default)]
    pub steam: Option<String>,
}

/// How lively it is.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lively {
    /// From one train to the next, metres of the street, and how fast they go, metres of the street a second.
    pub apart_m: f64,
    pub speed: f64,
}

pub use humanity_core::uses::Uses;

/// A railroad on a line.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Railroad {
    /// The look of the lines it lies on (`ways` in data/marks/paths.ron).
    pub on: Look,
    /// How far off the trains are seen and the track, metres: beyond that is the flat line.
    pub seen_m: f64,
    pub track_m: f64,
    /// How many engines have steam: the nearest ones.
    pub steaming: usize,
    /// How large everything is beside the real thing.
    pub scale: f32,
    pub real: Lively,
    pub show: Lively,
    /// How high the top of the rails is over the ground, real metres.
    pub rails_m: f32,
    /// A piece of track, and a shorter one for bends: how long it is, and its parts, from the ground up.
    pub track: Piece,
    pub bend: Piece,
    /// The trains, one after the other, by their cars' names, the first at the front.
    pub trains: Vec<Vec<String>>,
    pub cars: BTreeMap<String, Car>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub long: f32,
    pub parts: Vec<Part>,
}

/// data/marks/living.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Living {
    pub uses: Uses,
    /// How far off things have all their corners, metres: beyond, simpler ones do.
    pub fine_m: f64,
    pub finishes: BTreeMap<String, Finish>,
    pub railroads: Vec<Railroad>,
    /// The other lines, and what lives there by its name (engine/living_strips.rs).
    pub strips: Vec<Strip>,
    /// The glass over the towns' avenues (engine/living_strings.rs).
    #[serde(default)]
    pub strings: Vec<Strings>,
    pub things: BTreeMap<String, Thing>,
}

impl Living {
    pub fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for r in &l.railroads {
            r.check(&l.finishes)?;
        }
        for (name, t) in &l.things {
            t.check().map_err(|e| format!("{name}: {e}"))?;
        }
        l.strips.iter().try_for_each(|s| s.check(&l.things))?;
        l.strings.iter().try_for_each(|s| s.check(|name| l.things.contains_key(name), |name| l.finishes.contains_key(name)))?;
        let laid = l.strips.iter().flat_map(|s| &s.laid).flat_map(|(a, b)| a.parts.iter().chain(&b.parts));
        if let Some(p) = l.things.values().flat_map(Thing::all_parts).chain(laid).find(|p| !l.finishes.contains_key(p.finish())) {
            return Err(format!("no finish is called {}", p.finish()));
        }
        if l.finishes.values().any(|f| ![f.glows, f.shines(0.0)].iter().all(|n| (0.0..=8000.0).contains(n)) || !(0.0..=1.0).contains(&f.metal) || !(0.02..=1.0).contains(&f.rough)) {
            return Err("glows goes from 0 to 8000 nits, metal from 0 to 1 and rough from 0.02 to 1".into());
        }
        if !(0.0..=60.0).contains(&l.fine_m) {
            return Err("fine_m goes from 0 to 60".into());
        }
        Ok(l)
    }
}

impl Living {
    /// The data folder's file, or the shipped one when it is missing or does not read (said in the log).
    pub(crate) fn read() -> Self {
        let dir = humanity_core::storage::data_dir();
        humanity_core::embedded_data::load_text_or_embedded(&dir, FILE, Self::parse).expect("the built-in marks/living.ron reads (a test reads it)")
    }
}

impl Railroad {
    fn lively(&self, uses: Uses) -> Lively {
        match uses {
            Uses::Real => self.real,
            Uses::Show => self.show,
        }
    }

    /// How long a train is on the street, metres.
    fn train_m(&self, train: &[String]) -> f64 {
        train.iter().map(|c| f64::from(self.cars[c].long * self.scale)).sum()
    }

    fn check(&self, finishes: &BTreeMap<String, Finish>) -> Result<(), String> {
        let ok = |what: &str, is: bool| if is { Ok(()) } else { Err(what.to_string()) };
        ok("scale goes from 0.005 to 0.1", (0.005..=0.1).contains(&self.scale))?;
        ok("seen_m and track_m go from 0 to 60", [self.seen_m, self.track_m].iter().all(|m| (0.0..=60.0).contains(m)))?;
        ok("at most 16 engines have steam", self.steaming <= 16)?;
        ok("there is one train or more, and each has a car", !self.trains.is_empty() && self.trains.iter().all(|t| !t.is_empty()))?;
        for name in self.trains.iter().flatten() {
            ok(&format!("no car is called {name}"), self.cars.contains_key(name))?;
        }
        let known = |of: &str| if finishes.contains_key(of) { Ok(()) } else { Err(format!("no finish is called {of}")) };
        for (what, p) in [("track", &self.track), ("bend", &self.bend)] {
            ok(&format!("{what}: long goes from 0.1 to 40"), (0.1..=40.0).contains(&p.long))?;
        }
        for (name, c) in &self.cars {
            ok(&format!("{name}: its trucks stand apart and inside it"), c.trucks.0 - c.trucks.1 > 0.2 * c.long && c.trucks.0 - c.trucks.1 < c.long)?;
            for w in &c.wheels {
                [&w.of, &w.with].iter().try_for_each(|f| known(f))?;
                ok(&format!("{name}: a wheel has 0 to 24 spokes and is larger than nothing"), w.spokes <= 24 && w.radius > 0.0 && w.wide > 0.0 && w.crank < w.radius)?;
            }
            if let Some(r) = &c.rods {
                known(&r.of)?;
                let wheels = [r.joins.0, r.joins.1, r.drives].iter().all(|n| c.wheels.get(*n).is_some_and(|w| w.crank > 0.0));
                ok(&format!("{name}: its rods hold wheels that have a crank"), wheels)?;
                ok(&format!("{name}: the rod to the piston reaches it"), (r.height - c.wheels[r.drives].radius).abs() + c.wheels[r.drives].crank < r.long)?;
            }
        }
        for p in self.track.parts.iter().chain(&self.bend.parts).chain(self.cars.values().flat_map(|c| &c.parts)) {
            known(p.finish())?;
            p.check()?;
        }
        for (what, l) in [("real", self.real), ("show", self.show)] {
            let longest = self.trains.iter().map(|t| self.train_m(t)).fold(0.0, f64::max);
            ok(&format!("{what}: a train is {longest:.2} m long, so apart_m is more than that"), l.apart_m > longest)?;
            ok(&format!("{what}: speed goes from 0 to 3"), (0.0..=3.0).contains(&l.speed))?;
        }
        Ok(())
    }
}

/// How a thing goes that moves with the wheels.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Moves {
    /// With the car alone.
    No,
    /// It rolls: a pair of wheels.
    Rolls { z: f32, radius: f32 },
    /// It is carried round by the wheels' cranks, on the left or, a quarter of a turn on, on the right.
    Round { z: f32, radius: f32, crank: f32, x: f32 },
    /// The rod between a crank and the piston, and what slides at its end.
    Drives { z: f32, radius: f32, crank: f32, x: f32, long: f32, height: f32, slides: bool },
    /// By itself, about this place: a wing, a tail.
    Itself { at: Vec3, how: How },
}

impl Moves {
    /// Where it stands on its car when that has gone so far (both in the size it is drawn).
    fn stands(self, run_m: f32) -> (Vec3, Quat) {
        let pin = |z: f32, radius: f32, crank: f32, x: f32| {
            let turned = run_m / radius + if x < 0.0 { std::f32::consts::FRAC_PI_2 } else { 0.0 };
            Vec3::new(x, radius + crank * turned.cos(), z + crank * turned.sin())
        };
        match self {
            Moves::No | Moves::Itself { .. } => (Vec3::ZERO, Quat::IDENTITY),
            Moves::Rolls { z, radius } => (Vec3::new(0.0, radius, z), Quat::from_rotation_x(run_m / radius)),
            Moves::Round { z, radius, crank, x } => (pin(z, radius, crank, x), Quat::IDENTITY),
            Moves::Drives { z, radius, crank, x, long, height, slides } => {
                let p = pin(z, radius, crank, x);
                let down = ((p.y - height) / long).clamp(-1.0, 1.0);
                if slides { (Vec3::new(x, height, p.z + long * (1.0 - down * down).sqrt()), Quat::IDENTITY) } else { (p, Quat::from_rotation_x(down.asin())) }
            }
        }
    }
}

impl Moves {
    /// The same for a part that moves by itself, on a thing of a strip.
    fn by_itself(self, p: &Put, now_s: f64) -> (Vec3, Quat) {
        let Moves::Itself { at, how } = self else { return (Vec3::ZERO, Quat::IDENTITY) };
        let turns = match how {
            How::Swings { cm, .. } if cm > 0.0 => p.went_m / f64::from(cm * CM * p.size),
            How::Swings { seconds, .. } | How::Turns { seconds, .. } => now_s / f64::from(seconds) + f64::from(p.off),
        };
        (at, swung(how, turns.rem_euclid(1.0) as f32))
    }
}

/// A part of a car or of the track: which mesh it is, and how it moves.
#[derive(Debug, Clone, Copy)]
struct Piecework {
    mesh: usize,
    /// The same a few steps off (`Living::fine_m`), with fewer corners: none for what is too fine to be seen from there.
    coarse: Option<usize>,
    moves: Moves,
}

/// What a railroad is made of, small, as meshes.
#[derive(Debug, Clone)]
struct Made {
    /// For each car by its place in `names`: its first part and the one after its last.
    cars: Vec<std::ops::Range<usize>>,
    names: Vec<String>,
    laid: Laid,
}

/// The ground of a line: a piece of it and a shorter one for bends, each its parts and how long it is, metres.
#[derive(Debug, Clone, Default)]
struct Laid {
    piece: (std::ops::Range<usize>, f32),
    bend: (std::ops::Range<usize>, f32),
    /// How far off it is seen.
    seen_m: f64,
}

/// The file as the renderer needs it.
#[derive(Debug, Clone)]
pub(crate) struct Built {
    pub living: Living,
    finishes: Vec<Finish>,
    /// Each with its finish: what many parts share is there once, such as all wheels of one size.
    meshes: Vec<(usize, Shape)>,
    parts: Vec<Piecework>,
    roads: Vec<Made>,
    /// For each strip what is laid there, and for each thing, in the order of their names, its first part and the one after its last.
    strips: Vec<Laid>,
    things: Vec<std::ops::Range<usize>>,
    strings: Vec<Strung>,
}

/// What one row of `strings` is drawn with.
#[derive(Debug, Clone)]
struct Strung {
    /// The wire's part, each piece's place among the things, and the two finishes that are dyed.
    wire: std::ops::Range<usize>,
    pieces: Vec<usize>,
    dyed: [usize; 2],
}

/// A pair of wheels, turned about their own axle: the right one a quarter of a turn on.
fn wheels(w: &Wheels, scale: f32, coarse: bool) -> Shapes {
    let mut out = Shapes::new();
    let (r, inner) = (w.radius, w.radius * 0.84);
    for side in [1.0f32, -1.0] {
        let at = w.x * side;
        let ring = |rings: Vec<(f32, f32)>, of: &str, sides: u32| Part::Turned { of: of.into(), at: (at, 0.0, 0.0), axis: Axis::X, rings: rings.into_iter().map(|(s, r)| (s * side, r)).collect(), both: false, times: 1, step: (0.0, 0.0, 0.0), flat: 1.0, sides };
        // The tire, with its flange on the inner side.
        let (a, b, f) = (-0.5 * w.wide, 0.5 * w.wide, -0.3 * w.wide);
        ring(vec![(a, inner), (a, r * 1.06), (f, r * 1.06), (f, r), (b, r), (b, inner), (a, inner)], &w.of, 20).add(&mut out, scale, coarse);
        let hub = r * if w.crank > 0.0 { 0.26 } else { 0.2 };
        ring(vec![(a, hub), (b * 1.1, hub)], &w.with, 10).add(&mut out, scale, coarse);
        if w.spokes == 0 {
            ring(vec![(a * 0.5, inner), (b * 0.5, inner)], &w.with, 20).add(&mut out, scale, coarse);
        }
        let quarter = if side < 0.0 { std::f32::consts::FRAC_PI_2 } else { 0.0 };
        for k in 0..w.spokes {
            let mut one = Shape::default();
            one.block(Vec3::new(0.0, 0.5 * (hub + inner), 0.0), Vec3::new(w.wide * 0.4, inner - hub * 0.8, r * 0.09), (0.0, 0.3));
            let turn = Quat::from_rotation_x(quarter + std::f32::consts::TAU * k as f32 / w.spokes as f32);
            one.placed(|p| (turn * p + Vec3::X * at) * scale, |n| turn * n);
            out.entry(w.with.clone()).or_default().join(one);
        }
        if w.crank > 0.0 {
            // The pin its rod is held by, and the weight across from it.
            for (up, size, thick) in [(w.crank, 0.12, 0.8), (-0.62 * r, 0.3, 0.2)] {
                let mut one = Shape::default();
                one.block(Vec3::new(side * w.wide * thick, up, 0.0), Vec3::new(w.wide, r * size, r * size * if up < 0.0 { 2.6 } else { 1.0 }), (0.0, 0.0));
                let turn = Quat::from_rotation_x(quarter);
                one.placed(|p| (turn * p + Vec3::X * at) * scale, |n| turn * n);
                out.entry(w.with.clone()).or_default().join(one);
            }
        }
    }
    let axle = Part::Turned { of: w.with.clone(), at: (-w.x, 0.0, 0.0), axis: Axis::X, rings: vec![(0.0, 0.07), (2.0 * w.x, 0.07)], both: false, times: 1, step: (0.0, 0.0, 0.0), flat: 1.0, sides: 6 };
    axle.add(&mut out, scale, coarse);
    out
}

impl Built {
    pub(crate) fn of(living: Living) -> Self {
        let names: Vec<&String> = living.finishes.keys().collect();
        let (mut meshes, mut parts) = (Vec::<(usize, Shape)>::new(), Vec::new());
        let mut mesh = |of: &str, shape: Shape| {
            let finish = names.iter().position(|n| **n == of).expect("checked when it was read");
            meshes.iter().position(|(f, s)| *f == finish && *s == shape).unwrap_or_else(|| {
                meshes.push((finish, shape));
                meshes.len() - 1
            })
        };
        // Both hold the same finishes in the same order.
        let mut add = |make: &dyn Fn(bool) -> Shapes, moves: Moves| {
            for ((of, fine), coarse) in make(false).into_iter().zip(make(true).into_values()) {
                let coarse = (!coarse.corners.is_empty()).then(|| mesh(&of, coarse));
                parts.push(Piecework { mesh: mesh(&of, fine), coarse, moves });
            }
            parts.len()
        };
        let nothing = |_: bool| Shapes::new();
        let mut roads = Vec::new();
        for r in &living.railroads {
            let k = r.scale;
            let mut first = add(&nothing, Moves::No);
            let mut cars = Vec::new();
            for c in r.cars.values() {
                add(&|coarse| shapes(&c.parts, k, coarse), Moves::No);
                for w in &c.wheels {
                    add(&|coarse| wheels(w, k, coarse), Moves::Rolls { z: w.z * k, radius: w.radius * k });
                }
                if let Some(d) = &c.rods {
                    let (a, b) = (&c.wheels[d.joins.0], &c.wheels[d.joins.1]);
                    let w = &c.wheels[d.drives];
                    let bar = |from: f32, to: f32, thick: f32, boss: f32, coarse: bool| {
                        let mut parts = vec![Part::Block { of: d.of.clone(), at: (0.0, 0.0, 0.5 * (from + to)), size: (d.thick * 0.5, thick, to - from), both: false, times: 1, step: (0.0, 0.0, 0.0), leans: (0.0, 0.0) }];
                        for z in [from, to] {
                            parts.push(Part::Turned { of: d.of.clone(), at: (-0.5 * d.thick, 0.0, z), axis: Axis::X, rings: vec![(0.0, boss), (d.thick, boss)], both: false, times: 1, step: (0.0, 0.0, 0.0), flat: 1.0, sides: 10 });
                        }
                        shapes(&parts, k, coarse)
                    };
                    for x in [d.x, -d.x] {
                        add(&|coarse| bar(b.z - a.z, 0.0, d.thick, d.thick * 0.9, coarse), Moves::Round { z: a.z * k, radius: a.radius * k, crank: a.crank * k, x: x * k });
                        // The rod to the piston runs outside the other.
                        let out = x + d.thick * 1.2 * x.signum();
                        let drives = |slides: bool| Moves::Drives { z: w.z * k, radius: w.radius * k, crank: w.crank * k, x: out * k, long: d.long * k, height: d.height * k, slides };
                        add(&|coarse| bar(0.0, d.long, d.thick, d.thick * 0.9, coarse), drives(false));
                        add(&|coarse| bar(0.0, d.piston, d.thick * 0.6, d.thick * 0.8, coarse), drives(true));
                    }
                }
                let last = add(&nothing, Moves::No);
                cars.push(first..last);
                first = last;
            }
            let track = first..add(&|coarse| shapes(&r.track.parts, k, coarse), Moves::No);
            let bend = track.end..add(&|coarse| shapes(&r.bend.parts, k, coarse), Moves::No);
            roads.push(Made { cars, names: r.cars.keys().cloned().collect(), laid: Laid { piece: (track, r.track.long * k), bend: (bend, r.bend.long * k), seen_m: r.track_m } });
        }
        let mut strips = Vec::new();
        for s in &living.strips {
            let mut piece = |p: Option<&Piece>| {
                let first = add(&nothing, Moves::No);
                p.map_or((first..first, 1.0), |p| (first..add(&|coarse| shapes(&p.parts, CM, coarse), Moves::No), p.long * CM))
            };
            strips.push(Laid { piece: piece(s.laid.as_ref().map(|l| &l.0)), bend: piece(s.laid.as_ref().map(|l| &l.1)), seen_m: s.laid_m });
        }
        let mut things = Vec::new();
        for t in living.things.values() {
            let first = add(&nothing, Moves::No);
            add(&|coarse| shapes(&t.parts, CM, coarse), Moves::No);
            for m in &t.moving {
                add(&|coarse| shapes(&m.parts, CM, coarse), Moves::Itself { at: Vec3::from(m.at) * CM, how: m.how });
            }
            things.push(first..add(&nothing, Moves::No));
        }
        let mut wires = Vec::new();
        for s in &living.strings {
            let first = add(&nothing, Moves::No);
            wires.push(first..add(&|coarse| Shapes::from([(s.wire.0.clone(), s.wire(coarse))]), Moves::No));
        }
        // (Both names were checked when it was read.)
        let thing = |name: &String| living.things.keys().position(|n| n == name).unwrap_or(0);
        let finish = |name: &String| names.iter().position(|n| *n == name).unwrap_or(0);
        let strings = living.strings.iter().zip(wires);
        let strings = strings.map(|(s, wire)| Strung { wire, pieces: s.pieces.iter().map(|p| thing(&p.is)).collect(), dyed: [finish(&s.dyed.0), finish(&s.dyed.1)] }).collect();
        let finishes = living.finishes.values().copied().collect();
        Self { living, finishes, meshes, parts, roads, strips, things, strings }
    }

    /// A part's mesh as it is drawn so many metres off.
    fn mesh(&self, part: usize, off_m: f64) -> Option<usize> {
        let p = &self.parts[part];
        if off_m > self.living.fine_m { p.coarse } else { Some(p.mesh) }
    }
}

/// Where a car is, this moment.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rides {
    /// Its place in the railroad's cars.
    car: usize,
    /// The number of its train.
    train: i64,
    first: bool,
    /// Its middle, at the top of the rails if those lay on the ground, its up and its way: the plan's metres.
    on: Spot,
    /// How much of it is there, 0 to 1: it comes up out of the ground where its line begins, and is gone at the door.
    there: f32,
}

/// How much of what is so far from where it begins or ends is there.
pub(super) fn comes_up(m: f64, over: f64) -> f32 {
    let t = (m / over).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

/// Every car on these tracks when the trains have gone `run_m`.
fn riding(r: &Railroad, made: &Made, lively: Lively, tracks: &Tracks, run_m: f64) -> Vec<Rides> {
    let mut out = Vec::new();
    let k = f64::from(r.scale);
    let trains = r.trains.len();
    let apart = lively.apart_m * trains as f64;
    for (t, train) in r.trains.iter().enumerate() {
        let mut behind = 0.0;
        for (n, name) in train.iter().enumerate() {
            let c = &r.cars[name];
            let car = made.names.iter().position(|c| c == name).expect("checked when it was read");
            let (front, rear) = (f64::from(c.trucks.0) * k, f64::from(c.trucks.1) * k);
            let middle = behind + 0.5 * f64::from(c.long) * k;
            behind += f64::from(c.long) * k;
            // Where its rear truck is says which stretch it is on: from there on there is one way only.
            let shift = (lively.apart_m * t as f64 + middle - rear - run_m).rem_euclid(apart);
            let whole = ((lively.apart_m * t as f64 + middle - rear - run_m) / apart).floor() as i64;
            for (i, s, number, left) in tracks.each(apart, shift, f64::INFINITY) {
                let (Some(a), Some(b)) = (tracks.at(i, s), tracks.at(i, s + front - rear)) else { continue };
                let way = b.at - a.at;
                let share = -rear / (front - rear);
                let on = Spot { at: a.at + way * share, up: (a.up + b.up).normalize(), ahead: way.normalize() };
                let there = comes_up(left + rear, 0.3) * if tracks.stretches[i].begins { comes_up(s, 0.5) } else { 1.0 };
                out.push(Rides { car, train: (number - whole) * trains as i64 + t as i64, first: n == 0, on, there });
            }
        }
    }
    out
}

/// Where a line's names stand on a stretch: no track is laid over them, and the trains go over the paving there. The shader's own
/// numbers (`way_draw`): a dot's size, and how much later each line's names come than its neighbor's.
fn names_on(t: &Stretch, line: usize, name: Option<&Name>, apart_m: f64) -> Vec<(f64, f64)> {
    let (Some(whole), Some(name)) = (t.piece_m, name.filter(|n| n.wide > 0)) else { return Vec::new() };
    let apart = whole / (whole / apart_m + 0.5).floor().max(1.0);
    let long = f64::from(name.wide) * 0.0037;
    (0..(whole / apart).round() as i64)
        .map(|n| (n as f64 + 0.5) * apart - 0.5 * long + 0.32 * (line as f64 - 2.0))
        .filter(|from| from + long + 0.1 < t.long_m)
        .map(|from| (from - 0.08, from + long + 0.08))
        .collect()
}

/// For every stretch where the line's name stands.
fn named(tracks: &Tracks, line: usize, name: Option<&Name>, apart_m: f64) -> Vec<Vec<(f64, f64)>> {
    tracks.stretches.iter().map(|t| names_on(t, line, name, apart_m)).collect()
}

/// The pieces of ground on a stretch: from and to, metres along it, and whether each is a short one for a bend.
fn laid(l: &Laid, t: &Stretch, names: &[(f64, f64)]) -> Vec<(f64, f64, bool)> {
    let mut out = Vec::new();
    for (from, to, bends) in t.cuts() {
        let long = f64::from(if bends { l.bend.1 } else { l.piece.1 });
        let many = ((to - from) / long).round().max(1.0);
        let each = (to - from) / many;
        for n in 0..many as i64 {
            let a = from + n as f64 * each;
            if names.iter().all(|(x, y)| a + each <= *x || a >= *y) {
                out.push((a, a + each, bends));
            }
        }
    }
    out
}

/// Turned to look along `ahead`, with `up` over it.
fn looks(up: Vec3, ahead: Vec3) -> Quat {
    let x = up.cross(ahead).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, ahead.cross(x), ahead))
}

/// The steam of an engine that is played.
#[derive(Debug, Clone, Copy)]
struct Steams {
    train: i64,
    at: DVec3,
    play: PlayId,
}

/// How much larger the glass over the avenues is than what lives on the lines: it has all its corners that much farther off.
const LARGE: f64 = 9.0;

/// The living lines near the eye.
#[derive(Default)]
pub(crate) struct LivingLines {
    built: Option<Arc<Built>>,
    /// What the renderer holds, and which file it was made from.
    of: Option<Arc<Built>>,
    meshes: Vec<usize>,
    materials: Vec<usize>,
    lit: f32,
    /// This frame's copies a mesh, the memory kept.
    groups: Vec<Vec<CopyInstance>>,
    steams: Vec<Steams>,
    /// The light under the glass over the avenues, with its row of data/marks/kinds.ron: engine/marks.rs lays it with the next frame's marks.
    pub(crate) casts: Vec<(String, Vec<Cast>)>,
}

/// Where a frame is seen from, and when.
pub(crate) struct Seen<'a> {
    /// The eye in the plan's metres, and in render space with the way it looks.
    pub eye: DVec3,
    pub looks: (Vec3, Vec3),
    pub to_render: &'a Pose,
    /// The ship's own frame, which what flies off a thing is played in.
    pub home: humanity_ship::home_frame::HomeFrame,
    /// The trams' clock, real seconds; None: whoever looks asked for less motion.
    pub now_s: Option<f64>,
    /// How far over grass at a place in render space leans from somebody's feet, 0 to 1, by the ground's up.
    pub walked: &'a dyn Fn(Vec3, Vec3) -> f32,
    /// What the glass over the avenues hangs from.
    pub lamps: Option<&'a StreetLamps>,
}

/// A place in render space, given in the ship's own metres: the street turns with its ring under render space, and steam let go there
/// was swept off at once and never seen (2026-12-28).
fn aboard(home: &humanity_ship::home_frame::HomeFrame, at: Vec3, up: Vec3, ahead: Vec3) -> Place {
    let p = home.to_home(at);
    let back = home.turn_at(p).inverse();
    Place { up: back * up, ..Place::home(p) }.facing(back * ahead)
}

/// The lines of one ring.
pub(crate) struct OnRing<'a> {
    pub on: (&'a humanity_ship::ship_gen::RingGrid, &'a humanity_ship::floor::Floor),
    pub net: &'a Net,
    pub left: &'a [Left],
}

impl LivingLines {
    /// The file was saved.
    pub(crate) fn reread(&mut self) {
        self.built = None;
    }

    /// Nothing of it is seen: down on a planet, or on a level without it.
    pub(crate) fn none(&mut self, effects: &mut EffectPlayer) {
        self.groups.iter_mut().for_each(Vec::clear);
        self.casts.clear();
        self.steams.drain(..).for_each(|s| effects.end(s.play));
    }

    /// This frame's trains and track.
    pub(crate) fn step(&mut self, read: impl FnOnce() -> Living, (ways, names): (&Ways, &[Option<Name>]), rings: &[OnRing], seen: &Seen, effects: &mut EffectPlayer) {
        let built = self.built.get_or_insert_with(|| Arc::new(Built::of(read()))).clone();
        self.groups.iter_mut().for_each(Vec::clear);
        self.groups.resize_with(built.meshes.len(), Vec::new);
        let mut engines: Vec<(f64, i64, DVec3, Place, String)> = Vec::new();
        for (r, made) in built.living.railroads.iter().zip(&built.roads) {
            let lively = r.lively(built.living.uses);
            let run_m = seen.now_s.unwrap_or(0.0) * lively.speed;
            for ring in rings {
                for (line, _) in ways.lines.iter().enumerate().filter(|(_, l)| l.look == r.on) {
                    let Some(left) = ring.left.get(line) else { continue };
                    let tracks = Tracks::near(ring.on, ring.net, ways, left, seen.eye, r.seen_m);
                    let names = named(&tracks, line, names.get(line).and_then(Option::as_ref), f64::from(ways.names_m));
                    self.lay(&made.laid, &built, &tracks, &names, seen);
                    for c in riding(r, made, lively, &tracks, run_m) {
                        self.ride(r, made, &built, &c, run_m, seen, &mut engines);
                    }
                }
            }
            engines.sort_by(|a, b| a.0.total_cmp(&b.0));
            engines.truncate(r.steaming);
        }
        self.steam(engines, seen.now_s.is_some(), effects);
        let things: Vec<&String> = built.living.things.keys().collect();
        for (strip, laid) in built.living.strips.iter().zip(&built.strips) {
            for ring in rings {
                for (line, _) in ways.lines.iter().enumerate().filter(|(_, l)| l.look == strip.on) {
                    let Some(left) = ring.left.get(line) else { continue };
                    let tracks = Tracks::near(ring.on, ring.net, ways, left, seen.eye, strip.seen_m);
                    let names = named(&tracks, line, names.get(line).and_then(Option::as_ref), f64::from(ways.names_m));
                    self.lay(laid, &built, &tracks, &names, seen);
                    let now_s = seen.now_s.unwrap_or(0.0);
                    for p in standing(strip, &things, &tracks, &names, seen.eye).iter().chain(&going(strip, &things, &tracks, built.living.uses, now_s, seen.eye)) {
                        self.put(&built, p, now_s, strip.seen_m, seen);
                    }
                }
            }
        }
        self.casts.clear();
        for (n, s) in built.living.strings.iter().enumerate() {
            let how = match built.living.uses {
                Uses::Real => &s.real,
                Uses::Show => &s.show,
            };
            let mut casts = Vec::new();
            for ring in rings {
                for way in seen.lamps.map_or_else(Vec::new, |lamps| lamps.across(ring.on.0, ring.on.1, seen.eye, s.seen_m)) {
                    self.string(&built, n, how, &way, seen, &mut casts);
                }
            }
            self.casts.push((how.light.kind.clone(), casts));
        }
    }

    /// One wire over an avenue with its glass, and the light under it.
    fn string(&mut self, built: &Built, n: usize, how: &Hung, way: &Across, seen: &Seen, casts: &mut Vec<Cast>) {
        let (s, strung) = (&built.living.strings[n], &built.strings[n]);
        let (middle, up, ahead) = frame(way);
        let turn = looks((seen.to_render.turn * up).as_vec3(), (seen.to_render.turn * ahead).as_vec3());
        // How much of what hangs there is seen: a copy's dissolve, or None.
        let there = |at: DVec3| {
            let here = seen.to_render.point(at).as_vec3();
            let there = comes_up(s.seen_m - at.distance(seen.eye), 0.15 * s.seen_m);
            ((here - seen.looks.0).dot(seen.looks.1) > -1.0 && there > 0.01).then_some((here, if there > 0.99 { 0.0 } else { there }))
        };
        let long = way.feet[0].distance(way.feet[1]);
        let hooks = middle + up * s.high_m;
        let shown = comes_up(s.seen_m - hooks.distance(seen.eye), 0.15 * s.seen_m);
        if shown > 0.01 {
            let size = Vec3::new(1.0, s.sags_m as f32, (long / WIRE_M) as f32);
            for part in strung.wire.clone() {
                let one = CopyInstance::new(seen.to_render.point(hooks).as_vec3(), turn, [1.0; 3], if shown > 0.99 { 0.0 } else { shown });
                self.part(built, part, hooks.distance(seen.eye) / LARGE, one.stretched(size));
            }
        }
        for g in s.on(how, way, seen.now_s) {
            let off = g.light.distance(seen.eye);
            let falls = comes_up(how.light.seen_m - off, 0.3 * how.light.seen_m);
            if falls > 0.01 {
                casts.push(s.cast(how, (up, ahead), &g, falls));
            }
            let Some((at, fade)) = there(g.at) else { continue };
            for part in built.things[strung.pieces[g.piece]].clone() {
                let finish = built.meshes[built.parts[part].mesh].0;
                let dye = &s.dyes[g.dye];
                let dye = if finish == strung.dyed[0] { dye.0 } else if finish == strung.dyed[1] { dye.1 } else { [1.0; 3] };
                self.part(built, part, g.at.distance(seen.eye) / LARGE, CopyInstance::new(at, turn * g.turned, dye, fade).stretched(Vec3::splat(how.size)));
            }
        }
    }

    /// One part more: with all its corners near, and fewer a few steps off.
    fn part(&mut self, built: &Built, n: usize, off_m: f64, one: CopyInstance) {
        if let Some(mesh) = built.mesh(n, off_m) {
            self.groups[mesh].push(one);
        }
    }

    /// One thing of a strip.
    fn put(&mut self, built: &Built, p: &Put, now_s: f64, seen_m: f64, seen: &Seen) {
        let off = p.on.at.distance(seen.eye);
        let (at, up, ahead) = (seen.to_render.point(p.on.at).as_vec3(), (seen.to_render.turn * p.on.up).as_vec3(), (seen.to_render.turn * p.on.ahead).as_vec3());
        let near = p.near_m.map_or(1.0, |m| comes_up(m - off, 0.4 * m));
        let Some(there) = Self::there(seen, at, up, p.there * near, off, seen_m) else { return };
        let (turn, size) = (looks(up, ahead), Vec3::new(p.size, p.size, p.size * p.long));
        for n in built.things[p.thing].clone() {
            let (moved, turned) = built.parts[n].moves.by_itself(p, now_s);
            self.part(built, n, off, CopyInstance::new(at + turn * (moved * size), turn * turned, [1.0; 3], there).stretched(size));
        }
    }

    /// The share of something that is there at so far from the eye, or None: it is not seen.
    fn there(seen: &Seen, at: Vec3, up: Vec3, there: f32, off_m: f64, seen_m: f64) -> Option<f32> {
        if (at - seen.looks.0).dot(seen.looks.1) < -0.3 {
            return None;
        }
        // Whoever walks through them takes them along for a moment.
        let there = there * comes_up(seen_m - off_m, 0.15 * seen_m) * (1.0 - 0.9 * (seen.walked)(at, up).clamp(0.0, 1.0));
        // (A copy's own dissolve: 0 is all of it.)
        (there > 0.01).then(|| if there > 0.99 { 0.0 } else { there })
    }

    fn lay(&mut self, ground: &Laid, built: &Built, tracks: &Tracks, names: &[Vec<(f64, f64)>], seen: &Seen) {
        if ground.piece.0.is_empty() {
            return;
        }
        for (i, (t, names)) in tracks.stretches.iter().zip(names).enumerate() {
            let Some(near) = tracks.near_part(t, ground.seen_m) else { continue };
            for (from, to, bends) in laid(ground, t, names) {
                let middle = 0.5 * (from + to);
                if middle < near.0 || middle > near.1 {
                    continue;
                }
                let Some(m) = tracks.at(i, middle) else { continue };
                let off = m.at.distance(seen.eye);
                if off > ground.seen_m {
                    continue;
                }
                let (at, up, ahead) = (seen.to_render.point(m.at).as_vec3(), (seen.to_render.turn * m.up).as_vec3(), (seen.to_render.turn * m.ahead).as_vec3());
                let ends = comes_up(t.left_m + t.long_m - to, 0.2) * if t.begins { comes_up(from, 0.4) } else { 1.0 };
                let Some(there) = Self::there(seen, at, up, ends, off, ground.seen_m) else { continue };
                let (which, long) = if bends { &ground.bend } else { &ground.piece };
                let one = CopyInstance::new(at, looks(up, ahead), [1.0; 3], there).stretched(Vec3::new(1.0, 1.0, (to - from) as f32 / long + 0.005));
                for n in which.clone() {
                    self.part(built, n, off, one);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn ride(&mut self, r: &Railroad, made: &Made, built: &Built, c: &Rides, run_m: f64, seen: &Seen, engines: &mut Vec<(f64, i64, DVec3, Place, String)>) {
        let off = c.on.at.distance(seen.eye);
        let top = c.on.at + c.on.up * f64::from(r.rails_m * r.scale);
        let (at, up, ahead) = (seen.to_render.point(top).as_vec3(), (seen.to_render.turn * c.on.up).as_vec3(), (seen.to_render.turn * c.on.ahead).as_vec3());
        let Some(there) = Self::there(seen, at, up, c.there, off, r.seen_m) else { return };
        let turn = looks(up, ahead);
        for n in made.cars[c.car].clone() {
            // It turns once in so many metres: what is left over a turn is small enough for an f32.
            let run = |radius: f32| run_m.rem_euclid(f64::from(radius) * std::f64::consts::TAU) as f32;
            let (moved, turned) = match built.parts[n].moves {
                m @ (Moves::Rolls { radius, .. } | Moves::Round { radius, .. } | Moves::Drives { radius, .. }) => m.stands(run(radius)),
                Moves::No | Moves::Itself { .. } => (Vec3::ZERO, Quat::IDENTITY),
            };
            self.part(built, n, off, CopyInstance::new(at + turn * moved, turn * turned, [1.0; 3], there));
        }
        if let Some(effect) = r.cars[&made.names[c.car]].steam.as_ref().filter(|_| there == 0.0) {
            engines.push((off, c.train, c.on.at, aboard(&seen.home, at, up, ahead), effect.clone()));
        }
    }

    /// An engine keeps its steam while it runs on; one that is gone leaves what hangs in the air.
    fn steam(&mut self, engines: Vec<(f64, i64, DVec3, Place, String)>, moves: bool, effects: &mut EffectPlayer) {
        let mut was = std::mem::take(&mut self.steams);
        for (_, train, at, place, effect) in engines.into_iter().filter(|_| moves) {
            let old = was.iter().position(|s| s.train == train && s.at.distance_squared(at) < 1.0 && effects.is_playing(s.play)).map(|i| was.swap_remove(i));
            let play = match old {
                Some(s) => {
                    effects.move_to(s.play, place);
                    Some(s.play)
                }
                None => effects.play(&effect, place),
            };
            self.steams.extend(play.map(|play| Steams { train, at, play }));
        }
        was.into_iter().for_each(|s| effects.end(s.play));
    }

    /// Adds them to the frame's copies. `lit`: how far the streets' lamps are up, 0 to 1.
    pub(crate) fn place(&mut self, renderer: &mut Renderer, lit: f32, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) {
        if self.groups.iter().all(Vec::is_empty) {
            return;
        }
        let Some(built) = self.built.clone() else { return };
        self.ready(renderer, &built, lit);
        for (n, group) in self.groups.iter().enumerate().filter(|(_, g)| !g.is_empty()) {
            let first = placed.len() as u32;
            placed.extend_from_slice(group);
            draws.push(CopyDraw { mesh: self.meshes[n], material: self.materials[built.meshes[n].0], at: first..placed.len() as u32, see_through: false });
        }
    }

    /// Their meshes and materials, made the first time one is near and again when the file was read again.
    fn ready(&mut self, renderer: &mut Renderer, built: &Arc<Built>, lit: f32) {
        let new = !self.of.as_ref().is_some_and(|b| Arc::ptr_eq(b, built));
        if new {
            for (n, (_, shape)) in built.meshes.iter().enumerate() {
                let mesh = if shape.corners.is_empty() { Mesh::placeholder(&renderer.device) } else { Mesh::from_vertices(&renderer.device, &shape.points, &shape.corners) };
                match self.meshes.get(n) {
                    Some(&slot) => renderer.replace_mesh(slot, mesh),
                    None => self.meshes.push(renderer.add_mesh(mesh)),
                }
            }
            self.of = Some(built.clone());
        }
        if !new && (self.lit - lit).abs() < 0.004 {
            return;
        }
        self.lit = lit;
        for (n, f) in built.finishes.iter().enumerate() {
            let ([r, g, b], glows) = (f.color, light::units(f.shines(lit), [1.0; 3]) / light::GLOW_UNITS);
            match self.materials.get(n) {
                Some(&slot) => renderer.update_material_full(slot, [r, g, b, 1.0], f.metal, f.rough, 1.0, glows),
                None => self.materials.push(renderer.add_material_full([r, g, b, 1.0], f.metal, f.rough, 1.0, glows)),
            }
        }
    }
}

#[cfg(test)]
#[path = "living_lines_tests.rs"]
mod tests;
