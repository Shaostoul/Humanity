//! THE TRAM'S TIMETABLE (home-grid.md section 12.6 and section 15 rung 7): where every car of a line is
//! at a moment, and whether its doors are open, from the moment alone.
//!
//! WHY A TIMETABLE. Every game aboard works out the same car at the same place from the shared clock, so
//! a tram costs no messages (CLAUDE.md, the compute and bandwidth budget), nobody drives it, and a person
//! who joins sees it where everyone else does. A lift goes when it is called; a tram goes when it goes,
//! and the board on the platform says when that is.
//!
//! THE RIDE. A car eases away and eases to a stand: its speed follows 3u^2 - 2u^3 over the ramp, so the
//! push on a standing rider starts and ends at nothing and is `push_m_s2` at its most. Between ramps it
//! holds `speed_m_s`; a hop too short to reach that peaks lower. Along the ring's axis a rider's weight
//! never changes with the speed (12.1), so the line can be fast.
//!
//! WHERE IT RUNS. Straight along the ring's axis on the lower deck, beside the platform of every stop
//! (`TramLine::calls_at`, zones `<stop>-platform` the generator stands from data/ship/tram_stop.ron), its
//! floor level with theirs. A glass wall with doors stands along each platform's edge, as on every
//! driverless line, and opens only onto a car standing there, so nobody can be on the track.
//!
//! Pure numbers: seconds in, metres out. The clock and the lengths along the line are f64.

use std::path::Path;

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::home_structure::{FloorSlab, HomeStructure, InteriorWall, PlacedLight, ShellCut};
use crate::ring_plots::{centre_of, SharedPlace};
use crate::ship_structure::{ShipStructure, ShipZone};
use crate::wall_collision::{SegmentKind, WallSegment};
use crate::ways::{Ways, TRAM};

/// What every stop is built from, relative to the data dir.
pub const TRAM_STOP_FILE: &str = "ship/tram_stop.ron";

/// The purpose of a stop's hall and platform (`ShipZone::purpose`): the town centre's and the mall's.
const STOP_PURPOSE: &str = "commons";

/// Between a platform's edge and a car's side, metres (S30's 75 mm at most).
pub const GAP_M: f32 = 0.06;
/// How far a car's doors must have opened before a person fits through: a platform's own doors stop
/// being a wall at the same moment (`built_uses::shut_door_segments`).
pub const WALK_THROUGH: f32 = 0.5;
/// How high a body on a car's seats stops at, metres: their backs.
const BENCH_M: f32 = 0.9;
/// How long a bench of three seats is, metres, and how much room is left at the glass between two, at the least.
const BENCH_LONG_M: f32 = 1.56;
const AT_THE_GLASS_M: f32 = 1.2;
/// How far in from a platform's edge its glass wall reaches, metres (data/ship/tram_stop.ron).
const PLATFORM_GLASS_M: f32 = 0.1;
/// How far past its last stops the line's tunnel goes, metres: the car's half and room to stop short.
pub const OVERRUN_M: f32 = 14.8;

/// The id of stop `stop`'s platform zone.
pub fn platform_id(stop: &str) -> String {
    let (stop, centre) = centre_of(stop);
    format!("{stop}-platform{centre}")
}

/// The id of stop `stop`'s hall, under its place.
pub fn station_id(stop: &str) -> String {
    let (stop, centre) = centre_of(stop);
    format!("{stop}-station{centre}")
}

/// The id of the zone stop `stop`'s lifts and stair stand in, on the lowest floor.
pub fn foot_id(stop: &str) -> String {
    let (stop, centre) = centre_of(stop);
    format!("{stop}-foot{centre}")
}

/// Whether zone `id` is the foot of a stop.
pub fn is_foot(id: &str) -> bool {
    centre_of(id).0.ends_with("-foot")
}

/// data/ship/tram_stop.ron: one stop, stood under every shared place that names one
/// (`SharedPlace::tram_stop`), so a change to it changes every stop.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TramStop {
    /// The heads of its lifts and stair, on the place's own ground.
    pub head: StopHead,
    /// The foot of its lifts and its stair, on the lowest floor, with the way out to the halls there.
    pub foot: StopRoom,
    /// The hall between the lifts, the stair and the platform, hung under the deck with the line.
    pub hall: StopRoom,
    /// Where the cars stand beside, its z = 0 edge the track's side.
    pub platform: StopRoom,
}

/// The pieces a stop adds to the body of the place over it, in that body's metres.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopHead {
    pub walls: Vec<InteriorWall>,
    pub floors: Vec<FloorSlab>,
    pub lights: Vec<PlacedLight>,
}

/// One of a stop's rooms under the deck.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopRoom {
    /// Where its corner stands from the corner of the place over it, metres (y: how far down).
    pub at: (f32, f32, f32),
    pub body: HomeStructure,
}

impl TramStop {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(TRAM_STOP_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        ron::from_str(&text).map_err(|e| format!("{TRAM_STOP_FILE}: {e}"))
    }

    /// Stand the head on the place whose body is `body`.
    pub fn stand_head(&self, body: &mut HomeStructure) {
        body.walls.extend(self.head.walls.iter().cloned());
        body.floors.extend(self.head.floors.iter().cloned());
        body.lights.extend(self.head.lights.iter().cloned());
    }

    /// The hall, the platform and the foot of stop `stop` under the place labelled `place`, each `at` its corner from
    /// the place's. The words a person reads are the keys `ship_zones.<stop>_station`, `_platform` and `_foot`
    /// (`room_types::zone_words`); a stop with none reads by its place, "The Fore Green's station".
    pub fn rooms(&self, stop: &str, place: &str) -> [ShipZone; 3] {
        [(station_id(stop), "station", &self.hall), (platform_id(stop), "platform", &self.platform), (foot_id(stop), "lower station hall", &self.foot)].map(|(id, what, room)| ShipZone {
            id,
            label: format!("{place}'s {what}"),
            purpose: STOP_PURPOSE.to_string(),
            origin: room.at,
            body: room.body.clone(),
        })
    }
}

/// One tram line: where it calls (the places with a `tram_stop`, data/ship/shared_places.ron), how it runs and what its cars are
/// (data/ways/kinds.ron).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TramLine {
    pub id: String,
    /// Its stops from the ring's fore end aft, by id (`SharedPlace::tram_stop`).
    pub calls_at: Vec<String>,
    /// How many cars go to and fro. They share one track, so more than one waits for a second.
    pub cars: u32,
    pub running: Running,
    pub car: Car,
}

/// A line's car, metres: what is drawn, stood on and walked against is made from these.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Car {
    pub length_m: f32,
    pub width_m: f32,
    /// From its floor to its ceiling.
    pub height_m: f32,
    /// Its doors' middles, metres along from its own middle, and how wide each opens. The platforms'
    /// doors stand opposite them.
    pub doors_at_m: Vec<f32>,
    pub door_width_m: f32,
    /// How thick its sides and ends are.
    pub side_m: f32,
}

/// One bench of a car, metres from its middle: x along the car, y across it (toward the platform).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bench {
    pub lo: Vec2,
    pub hi: Vec2,
}

impl TramLine {
    /// The line through a town's places that are stops, from the ring's fore end aft, as data/ways/ has it run. None with fewer than
    /// two stops: it would go nowhere.
    pub fn through(ways: &Ways, places: &[SharedPlace]) -> Option<TramLine> {
        let (laid, kind) = ways.laid(TRAM)?;
        let runs = kind.tram.clone()?;
        let mut stops: Vec<&SharedPlace> = places.iter().filter(|p| p.tram_stop.is_some()).collect();
        stops.sort_by_key(|p| p.pair);
        let calls_at: Vec<String> = stops.into_iter().filter_map(|p| p.tram_stop.clone()).collect();
        let running = runs.running.moved_by(&runs.motor, runs.weighs.empty_t + runs.weighs.load_t);
        (calls_at.len() > 1).then(|| TramLine { id: "main-street".into(), calls_at, cars: laid.cars, running, car: runs.car })
    }
}

impl Car {
    /// Its benches, their backs to its sides, three seats each with room to stand at the glass between them: along the far side but
    /// for a clear middle, where a wheelchair or a pram stands, and between and beyond the doors on the platform's side.
    pub fn benches(&self) -> Vec<Bench> {
        const DEEP: f32 = 0.48;
        const CLEAR: f32 = 1.2;
        const BY_A_DOOR: f32 = 0.3;
        let (l, w) = (self.length_m * 0.5 - self.side_m - 0.1, self.width_m * 0.5 - self.side_m);
        let mut out = Vec::new();
        let mut along = |from: f32, to: f32, far: bool| {
            let (lo, hi) = if far { (-w, -w + DEEP) } else { (w - DEEP, w) };
            let n = ((to - from + AT_THE_GLASS_M) / (BENCH_LONG_M + AT_THE_GLASS_M)).floor();
            for k in 0..n.max(0.0) as u32 {
                // The first and the last at the stretch's two ends, the others evenly between them; a single one in its middle.
                let at = if n > 1.0 { k as f32 / (n - 1.0) } else { 0.5 };
                let x = from + (to - from - BENCH_LONG_M) * at;
                out.push(Bench { lo: Vec2::new(x, lo), hi: Vec2::new(x + BENCH_LONG_M, hi) });
            }
        };
        along(-l, -CLEAR, true);
        along(CLEAR, l, true);
        let mut doors = self.doors_at_m.clone();
        doors.sort_by(f32::total_cmp);
        let half = self.door_width_m * 0.5 + BY_A_DOOR;
        let mut from = -l;
        for to in doors.iter().map(|d| (d - half, d + half)).chain([(l, l)]) {
            along(from, to.0, false);
            from = to.1;
        }
        out
    }
}

/// How much a car weighs, tonnes: by itself, and what it carries at most.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weighs {
    pub empty_t: f64,
    pub load_t: f64,
}

/// What drives a line: the long motor in its beam.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Motor {
    /// How hard it pushes for as long as it runs, kilonewtons, and the most power it takes, kilowatts.
    pub thrust_kn: f64,
    pub power_kw: f64,
    /// How many times both it gives for a short while, and for how long at most, seconds.
    pub boost: f64,
    pub boost_s: f64,
}

/// A start's power is the greatest 69% of the way through it, where this share of the hardest push meets this share of the full speed:
/// 4u(1 - u) and 3u^2 - 2u^3, their product at its most.
const MOST_POWER: f64 = 0.66;

impl Motor {
    /// Every number above 0, and a boost that is one.
    pub fn validate(&self) -> Result<(), String> {
        for (name, v) in [("thrust_kn", self.thrust_kn), ("power_kw", self.power_kw)] {
            if !(v.is_finite() && v > 0.0) {
                return Err(format!("{name} must be a number above 0, not {v}"));
            }
        }
        if !(self.boost.is_finite() && self.boost >= 1.0 && self.boost_s.is_finite() && self.boost_s >= 0.0) {
            return Err(format!("boost ({}) must be 1 or more, and boost_s ({}) 0 or more", self.boost, self.boost_s));
        }
        Ok(())
    }

    /// How hard it starts `mass_t` tonnes on the level up to `speed_m_s`, metres a second squared at its most, where `most` is as hard
    /// as anybody may be pushed: with the boost where that lasts.
    pub fn push(&self, mass_t: f64, speed_m_s: f64, most: f64) -> f64 {
        let without = (self.thrust_kn / mass_t).min(self.power_kw / (MOST_POWER * mass_t * speed_m_s)).min(most);
        let with = (self.boost * without.max(0.0)).min(most);
        // The hardest start between the two that needs more than the motor gives by itself for no longer than it can.
        const STEPS: u32 = 100;
        (0..=STEPS).rev().map(|k| without + (with - without) * f64::from(k) / f64::from(STEPS)).find(|a| self.boosted_s(*a, without, speed_m_s) <= self.boost_s).unwrap_or(without)
    }

    /// For how long a start at `a` at its most pushes harder than `without`.
    fn boosted_s(&self, a: f64, without: f64, speed_m_s: f64) -> f64 {
        let share = (1.0 - without / a).max(0.0).sqrt();
        share * STEEPEST * speed_m_s / a
    }
}

/// How a line runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Running {
    /// Its speed between stops, metres a second.
    pub speed_m_s: f64,
    /// The most a rider is pushed, starting and stopping, metres a second squared.
    pub push_m_s2: f64,
    /// How long it stands at a stop, doors opening and closing in it, seconds.
    pub stand_s: f64,
    /// How long its doors take to open, and to close, seconds.
    pub doors_s: f64,
    /// From the doors shut to the car moving, seconds.
    pub shut_s: f64,
}

/// A car at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarAt {
    /// Metres along the line from its first stop.
    pub along_m: f64,
    /// Its speed, metres a second, toward the last stop above 0.
    pub speed_m_s: f64,
    /// Its doors: 0 shut, 1 open.
    pub doors: f32,
    /// The stop it stands at.
    pub at: Option<usize>,
    /// The stop it goes to next.
    pub next: usize,
}

impl CarAt {
    /// Whether it stands with its doors open wide enough to walk through.
    pub fn lets_out(&self) -> bool {
        self.at.is_some() && self.doors >= WALK_THROUGH
    }
}

/// A track kept apart from its ship (`Track::kept`). The relay keeps one a line, so it knows by the same
/// timetable where a rider can be (src/relay/handlers/move_check.rs).
#[derive(Debug, Clone, PartialEq)]
pub struct KeptTrack {
    line: TramLine,
    from: Vec3,
    stops_m: Vec<f64>,
}

impl KeptTrack {
    pub fn track(&self) -> Track<'_> {
        Track { line: &self.line, from: self.from, stops_m: self.stops_m.clone() }
    }
}

/// One hop: how long its ramps take, its top speed and how long it lasts.
#[derive(Debug, Clone, Copy)]
struct Hop {
    dist_m: f64,
    top_m_s: f64,
    ramp_s: f64,
    whole_s: f64,
}

/// 3u^2 - 2u^3 climbs at most 1.5 times as steep as a straight ramp.
const STEEPEST: f64 = 1.5;

impl Running {
    /// The same, as gently as `motor` starts and stops `mass_t` tonnes where that is gentler than a rider's comfort.
    pub fn moved_by(self, motor: &Motor, mass_t: f64) -> Running {
        Running { push_m_s2: motor.push(mass_t, self.speed_m_s, self.push_m_s2), ..self }
    }

    /// Every number above 0, and a stand long enough for its doors.
    pub fn validate(&self) -> Result<(), String> {
        for (name, v) in [("speed_m_s", self.speed_m_s), ("push_m_s2", self.push_m_s2), ("stand_s", self.stand_s), ("doors_s", self.doors_s)] {
            if !(v.is_finite() && v > 0.0) {
                return Err(format!("{name} must be a number above 0, not {v}"));
            }
        }
        if !(self.shut_s.is_finite() && self.shut_s >= 0.0) || self.stand_s < 2.0 * self.doors_s + self.shut_s {
            return Err(format!("stand_s ({}) must hold the doors opening, closing and shut_s", self.stand_s));
        }
        Ok(())
    }

    fn hop(&self, dist_m: f64) -> Hop {
        // Two ramps cover top x ramp together (each half of it); a shorter hop peaks where they meet.
        let full = STEEPEST * self.speed_m_s * self.speed_m_s / self.push_m_s2;
        let top_m_s = if dist_m >= full { self.speed_m_s } else { (dist_m * self.push_m_s2 / STEEPEST).sqrt() };
        let ramp_s = STEEPEST * top_m_s / self.push_m_s2;
        let whole_s = if top_m_s > 0.0 { dist_m / top_m_s + ramp_s } else { 0.0 };
        Hop { dist_m, top_m_s, ramp_s, whole_s }
    }

    /// How far it has come on a way of `dist_m` metres `t` seconds after it set off, and how fast it goes.
    pub fn along(&self, dist_m: f64, t: f64) -> (f64, f64) {
        self.hop(dist_m).at(t)
    }

    /// How long a car takes from one stop to the next, `dist_m` metres on, from moving to standing.
    pub fn hop_s(&self, dist_m: f64) -> f64 {
        self.hop(dist_m).whole_s
    }
}

impl Hop {
    /// How far it has come and how fast it goes, `t` seconds after it moved.
    fn at(&self, t: f64) -> (f64, f64) {
        if self.whole_s <= 0.0 {
            return (0.0, 0.0);
        }
        let t = t.clamp(0.0, self.whole_s);
        // The second ramp is the first run backwards.
        let ramp = |t: f64| {
            let u = (t / self.ramp_s).clamp(0.0, 1.0);
            (self.top_m_s * self.ramp_s * u * u * u * (1.0 - 0.5 * u), self.top_m_s * u * u * (3.0 - 2.0 * u))
        };
        let left = self.whole_s - t;
        if t < self.ramp_s {
            ramp(t)
        } else if left < self.ramp_s {
            let (d, v) = ramp(left);
            (self.dist_m - d, v)
        } else {
            (0.5 * self.top_m_s * self.ramp_s + self.top_m_s * (t - self.ramp_s), self.top_m_s)
        }
    }
}

/// A line where it stands aboard (`ShipStructure::tram_tracks`): its stops, metres along from the first,
/// and its service.
#[derive(Debug, Clone, PartialEq)]
pub struct Track<'a> {
    pub line: &'a TramLine,
    /// Where a car's middle stands at the first stop, on its floor (ship metres); the line runs along +x.
    pub from: Vec3,
    pub stops_m: Vec<f64>,
}

impl Track<'_> {
    /// A whole round of one car, there and back, seconds: every stop on the way each way, the two ends
    /// once each.
    pub fn round_s(&self) -> f64 {
        self.legs().map(|(_, _, h)| self.line.running.stand_s + h.whole_s).sum()
    }

    /// The round's hops in order, as (from stop, to stop, hop).
    fn legs(&self) -> impl Iterator<Item = (usize, usize, Hop)> + '_ {
        let n = self.stops_m.len();
        let out = (1..n).map(|i| (i - 1, i));
        let back = (1..n).rev().map(|i| (i, i - 1));
        out.chain(back).map(|(a, b)| (a, b, self.line.running.hop((self.stops_m[b] - self.stops_m[a]).abs())))
    }

    /// Car `car` at `now_s` on the shared clock. A line of fewer than two stops has its car stand at the
    /// first, doors open.
    pub fn car_at(&self, car: u32, now_s: f64) -> CarAt {
        let r = &self.line.running;
        let Some((a, b, hop, t)) = self.leg_at(car, now_s) else {
            return CarAt { along_m: self.stops_m.first().copied().unwrap_or(0.0), speed_m_s: 0.0, doors: 1.0, at: Some(0), next: 0 };
        };
        if t < r.stand_s {
            let closing = r.stand_s - r.shut_s - t;
            let doors = (t / r.doors_s).min(closing / r.doors_s).clamp(0.0, 1.0) as f32;
            return CarAt { along_m: self.stops_m[a], speed_m_s: 0.0, doors, at: Some(a), next: b };
        }
        let (d, v) = hop.at(t - r.stand_s);
        let way = if self.stops_m[b] >= self.stops_m[a] { 1.0 } else { -1.0 };
        CarAt { along_m: self.stops_m[a] + way * d, speed_m_s: way * v, doors: 0.0, at: None, next: b }
    }

    /// The hop car `car` is on at `now_s`, the stand before it counted in: from which stop, to which, the
    /// hop, and the seconds since the car came to that first stop. None for a line that goes nowhere.
    fn leg_at(&self, car: u32, now_s: f64) -> Option<(usize, usize, Hop, f64)> {
        let round = self.round_s();
        if round <= 0.0 {
            return None;
        }
        let mut t = (now_s + round * f64::from(car) / f64::from(self.line.cars.max(1))).rem_euclid(round);
        let mut last = None;
        for (a, b, hop) in self.legs() {
            let whole = self.line.running.stand_s + hop.whole_s;
            if t < whole {
                return Some((a, b, hop, t));
            }
            t -= whole;
            // Only rounding goes past the last hop, and its end is the round's start.
            last = Some((a, b, hop, whole));
        }
        last
    }

    /// Seconds until car `car` moves off, standing, or comes to its next stop, under way.
    pub fn left_s(&self, car: u32, now_s: f64) -> f64 {
        let stand = self.line.running.stand_s;
        self.leg_at(car, now_s).map_or(0.0, |(_, _, hop, t)| if t < stand { stand - t } else { stand + hop.whole_s - t })
    }

    /// Seconds until car `car` comes to its next stop, the rest of its stand here counted in.
    pub fn next_stop_s(&self, car: u32, now_s: f64) -> f64 {
        self.leg_at(car, now_s).map_or(0.0, |(_, _, hop, t)| self.line.running.stand_s + hop.whole_s - t)
    }

    /// Seconds until a car next opens its doors at stop `stop` going on to `toward` (either way at an
    /// end), and which car: 0 while one stands there with its doors open.
    pub fn next_at(&self, stop: usize, toward: Option<usize>, now_s: f64) -> Option<(f64, u32)> {
        let round = self.round_s();
        let mut before = 0.0;
        let mut best: Option<(f64, u32)> = None;
        for (a, b, hop) in self.legs() {
            if a == stop && toward.is_none_or(|w| w == b) {
                for car in 0..self.line.cars.max(1) {
                    let t = (now_s + round * f64::from(car) / f64::from(self.line.cars.max(1))).rem_euclid(round);
                    let open = self.line.running.stand_s - self.line.running.shut_s - self.line.running.doors_s;
                    let wait = if t >= before && t < before + open { 0.0 } else { (before - t).rem_euclid(round) };
                    if best.is_none_or(|(w, _)| wait < w) {
                        best = Some((wait, car));
                    }
                }
            }
            before += self.line.running.stand_s + hop.whole_s;
        }
        best
    }

    /// Where car `car`'s middle is at `now_s`, on its floor, and the car.
    pub fn car_pos(&self, car: u32, now_s: f64) -> (Vec3, CarAt) {
        let c = self.car_at(car, now_s);
        (self.from + Vec3::X * c.along_m as f32, c)
    }

    /// The car (and where its middle is) whose floor the point `feet` is over, at `now_s`.
    pub fn car_under(&self, feet: Vec3, now_s: f64) -> Option<(u32, Vec3)> {
        let c = &self.line.car;
        (0..self.line.cars).find_map(|car| {
            let (at, _) = self.car_pos(car, now_s);
            let d = feet - at;
            // Up to the platform's edge: the gap between is stepped over, not into.
            let across = -c.width_m * 0.5..=c.width_m * 0.5 + GAP_M;
            (d.x.abs() <= c.length_m * 0.5 && across.contains(&d.z) && (-0.3..c.height_m).contains(&d.y)).then_some((car, at))
        })
    }

    /// The line's cars at `now_s`: where each one's middle is on its floor, and the car.
    pub fn cars(&self, now_s: f64) -> impl Iterator<Item = (Vec3, CarAt)> + '_ {
        (0..self.line.cars).map(move |car| self.car_pos(car, now_s))
    }

    /// Each car's floor at `now_s` as a box a body stands on (its top the floor), out to the platforms'
    /// edge.
    pub fn floors(&self, now_s: f64) -> Vec<(Vec3, Vec3)> {
        let (l, w) = (self.line.car.length_m * 0.5, self.line.car.width_m * 0.5);
        self.cars(now_s).map(|(at, _)| (at + Vec3::new(-l, -0.12, -w), at + Vec3::new(l, 0.0, w + GAP_M))).collect()
    }

    /// The cars' sides and ends at `now_s`, for a body to stop at: whole, but for the doors on the
    /// platform's side while they stand open wide enough to walk through.
    pub fn walls(&self, now_s: f64) -> Vec<WallSegment> {
        let c = &self.line.car;
        let (l, w, half) = (c.length_m * 0.5, c.width_m * 0.5, c.side_m * 0.5);
        let mut out = Vec::new();
        for (at, car) in self.cars(now_s) {
            let mut wall = |a: (f32, f32), b: (f32, f32)| {
                out.push(WallSegment { a: (at.x + a.0, at.z + a.1), b: (at.x + b.0, at.z + b.1), half_thickness: half, y0: at.y, y1: at.y + c.height_m, kind: SegmentKind::Wall });
            };
            wall((-l, -w + half), (l, -w + half));
            wall((-l + half, -w), (-l + half, w));
            wall((l - half, -w), (l - half, w));
            let side = w - half;
            let mut from = -l;
            if car.lets_out() {
                let mut doors = c.doors_at_m.clone();
                doors.sort_by(f32::total_cmp);
                for d in doors {
                    wall((from, side), (d - c.door_width_m * 0.5, side));
                    from = d + c.door_width_m * 0.5;
                }
            }
            wall((from, side), (l, side));
            for b in c.benches() {
                let (z, deep) = ((b.lo.y + b.hi.y) * 0.5, (b.hi.y - b.lo.y) * 0.5);
                out.push(WallSegment { a: (at.x + b.lo.x, at.z + z), b: (at.x + b.hi.x, at.z + z), half_thickness: deep, y0: at.y, y1: at.y + BENCH_M, kind: SegmentKind::Wall });
            }
        }
        out
    }

    /// Where across the line (z) a body `radius` wide with its feet at `feet` belongs when it stands in a
    /// doorway whose doors are shut or shutting, or that its car has carried off (a game that stood still
    /// for seconds): in the car or on the platform, whichever it is more in. None for any other body.
    pub fn clear_of_doors(&self, feet: Vec3, radius: f32, now_s: f64) -> Option<f32> {
        let c = &self.line.car;
        let edge = self.from.z + c.width_m * 0.5 + GAP_M;
        let (inner, outer) = (edge - GAP_M - c.side_m - radius, edge + PLATFORM_GLASS_M + radius);
        if feet.z <= inner || feet.z >= outer || !(-0.3..c.height_m).contains(&(feet.y - self.from.y)) {
            return None;
        }
        if feet.z < edge {
            return self.cars(now_s).any(|(at, car)| (feet.x - at.x).abs() <= c.length_m * 0.5 && !car.lets_out()).then_some(inner);
        }
        let in_a_doorway = |stop: f64| c.doors_at_m.iter().any(|d| (feet.x - self.from.x - stop as f32 - d).abs() <= c.door_width_m * 0.5 + radius);
        self.stops_m.iter().enumerate().any(|(i, s)| in_a_doorway(*s) && self.doors_at(i, now_s) < WALK_THROUGH).then_some(outer)
    }

    /// Where on a platform to stand a body whose feet are on the track with no car under them: a game
    /// saved, or a connection lost, aboard a car that has since gone on. None for any other body.
    pub fn off_the_track(&self, feet: Vec3, now_s: f64) -> Option<Vec3> {
        if self.car_under(feet, now_s).is_some() {
            return None;
        }
        self.spot_for(feet)
    }

    /// The spot on the nearest platform where a body found on the track is stood, if its feet at `feet` are
    /// on it.
    pub fn spot_for(&self, feet: Vec3) -> Option<Vec3> {
        let out = self.line.car.width_m * 0.5 + GAP_M + 1.5;
        let nearest = |s: &&f64| (**s - f64::from(feet.x - self.from.x)).abs();
        self.holds(feet).then(|| self.stops_m.iter().min_by(|a, b| nearest(a).total_cmp(&nearest(b))))?.map(|s| self.from + Vec3::new(*s as f32, 0.0, out))
    }

    /// The track from end to end as a body could be on it, a box: from under its bed to a car's ceiling, out
    /// to the platforms' edge.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let c = &self.line.car;
        let edge = c.width_m * 0.5 + GAP_M;
        let last = self.stops_m.last().copied().unwrap_or(0.0) as f32;
        (self.from + Vec3::new(-OVERRUN_M, -1.5, -edge), self.from + Vec3::new(last + OVERRUN_M, c.height_m, edge))
    }

    fn holds(&self, feet: Vec3) -> bool {
        let (lo, hi) = self.bounds();
        feet.cmpge(lo).all() && feet.cmple(hi).all()
    }

    /// Whether a ride can have taken a body from `from` to `to` (both its feet): both are on the track, and a
    /// car has been over `to` within the last `late_s` seconds, by the timetable. It is asked of a body heard
    /// of late, so it does not ask how long the ride took.
    pub fn rode(&self, from: Vec3, to: Vec3, now_s: f64, late_s: f64) -> bool {
        if !self.holds(from) || !self.holds(to) {
            return false;
        }
        // A car turns round only while it stands, which is longer than a second: its places a second apart
        // span everywhere it has been.
        let half = f64::from(self.line.car.length_m) * 0.5 + 1.0;
        let x = f64::from(to.x - self.from.x);
        (0..self.line.cars).any(|car| {
            let been = (0..=late_s.ceil() as u32).map(|s| self.car_at(car, now_s - f64::from(s)).along_m);
            let (lo, hi) = been.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), m| (lo.min(m), hi.max(m)));
            (lo - half..=hi + half).contains(&x)
        })
    }

    /// The track, to keep apart from its ship.
    pub fn kept(&self) -> KeptTrack {
        KeptTrack { line: self.line.clone(), from: self.from, stops_m: self.stops_m.clone() }
    }

    /// The first moment of the first car's round when it stands at the stop named `stop`, its doors just
    /// open.
    pub fn stands_open(&self, stop: &str) -> Option<f64> {
        let k = self.line.calls_at.iter().position(|s| s == stop)?;
        let mut t = self.line.running.doors_s;
        for (at, _, hop) in self.legs() {
            if at == k {
                return Some(t);
            }
            t += self.line.running.stand_s + hop.whole_s;
        }
        None
    }

    /// How long a person counts on from stepping onto stop `a`'s platform to stepping out at `b`, seconds:
    /// half the time between two cars, the hops with the stands between, and the doors.
    pub fn trip_s(&self, a: usize, b: usize) -> f64 {
        self.round_s() / f64::from(self.line.cars.max(1)) * 0.5 + self.ride_s(a, b) + self.line.running.doors_s
    }

    /// How long the ride from stop `a` to stop `b` is, with the stands between, seconds.
    pub fn ride_s(&self, a: usize, b: usize) -> f64 {
        let r = &self.line.running;
        let (lo, hi) = (a.min(b), a.max(b));
        let hops: f64 = self.stops_m.get(lo..=hi).unwrap_or_default().windows(2).map(|w| r.hop_s(w[1] - w[0])).sum();
        hops + hi.saturating_sub(lo + 1) as f64 * r.stand_s
    }

    /// Where a person boards at stop `stop`, for each door of a car: on the platform before it, and in the
    /// car behind it.
    pub fn boards_at(&self, stop: usize) -> Vec<(Vec3, Vec3)> {
        let c = &self.line.car;
        let Some(along) = self.stops_m.get(stop) else { return Vec::new() };
        let doors = c.doors_at_m.iter().map(|d| self.from + Vec3::X * (*along as f32 + d));
        doors.map(|door| (door + Vec3::Z * (c.width_m * 0.5 + GAP_M + 1.0), door)).collect()
    }

    /// How far each platform reaches along the line, metres from the first stop (`ship`: the track's own).
    pub fn platforms(&self, ship: &ShipStructure) -> Vec<(f32, f32)> {
        let ids: Vec<String> = self.line.calls_at.iter().map(|s| platform_id(s)).collect();
        let zones = ids.iter().filter_map(|id| ship.zones.iter().find(|z| z.id == *id));
        zones.map(|z| (z.origin_vec().x - self.from.x, z.body.width)).map(|(a, w)| (a, a + w)).collect()
    }

    /// How far open the platform door whose bottom middle is `at` stands at `now_s` (`doors_at`); None for
    /// a door on none of this line's platforms' edges.
    pub fn door(&self, at: Vec3, now_s: f64) -> Option<f32> {
        Some(self.doors_at(self.stop_at_edge(at, 0.2)?, now_s))
    }

    /// Which stop's platform edge the point `at` lies on, within `reach` metres, if any: where a
    /// platform's doors stand.
    pub fn stop_at_edge(&self, at: Vec3, reach: f32) -> Option<usize> {
        let c = &self.line.car;
        let edge = self.from.z + c.width_m * 0.5 + GAP_M;
        if (at.z - edge).abs() > reach || (at.y - self.from.y).abs() > 1.0 {
            return None;
        }
        self.stops_m.iter().position(|s| (at.x - self.from.x - *s as f32).abs() <= c.length_m * 0.5)
    }

    /// How far the platform doors of stop `stop` stand open at `now_s`, 0 to 1: as far as those of the car
    /// standing there.
    pub fn doors_at(&self, stop: usize, now_s: f64) -> f32 {
        self.cars(now_s).filter(|(_, c)| c.at == Some(stop)).map(|(_, c)| c.doors).fold(0.0, f32::max)
    }
}

impl ShipStructure {
    /// Every tram line of the ship where it stands: each stop a car's middle, beside the middle of its
    /// platform's edge (the platform zone's z = 0). A line whose platforms are not aboard is left out.
    pub fn tram_tracks(&self) -> Vec<Track<'_>> {
        self.trams
            .iter()
            .filter_map(|line| {
                let mids: Option<Vec<Vec3>> = line
                    .calls_at
                    .iter()
                    .map(|s| {
                        let id = platform_id(s);
                        // From the end: the platforms are among the last places laid (`ring_plots::of_plan`), past a whole
                        // ring's streets and parks, and every frame asks this several times (0.3 ms each from the front).
                        let z = self.zones.iter().rev().find(|z| z.id == id)?;
                        Some(z.origin_vec() + Vec3::new(z.body.width * 0.5, 0.0, -(line.car.width_m * 0.5 + GAP_M)))
                    })
                    .collect();
                let mids = mids?;
                let from = *mids.first()?;
                Some(Track { line, from, stops_m: mids.iter().map(|m| f64::from(m.x) - f64::from(from.x)).collect() })
            })
            .collect()
    }

    /// Zone `zi`'s edge along the track, when it is a tram stop's platform: open to the walk wherever its
    /// design leaves it open, though no zone lies beyond it, only the track. What holds a person back there
    /// is the platform's own glass wall and its doors, shut but for a car standing at them (`Track::door`).
    pub fn platform_edge_cuts(&self, zi: usize) -> Vec<ShellCut> {
        let Some(z) = self.zones.get(zi) else { return Vec::new() };
        if !self.trams.iter().flat_map(|l| &l.calls_at).any(|s| platform_id(s) == z.id) {
            return Vec::new();
        }
        let open = crate::ship_structure::open_stretches(&z.body, (0.0, 0.0, 0.0), 0);
        open.into_iter().map(|(from, to)| ShellCut { edge: 0, at: from, width: to - from, base: 0.0, height: z.body.height }).collect()
    }

    /// Whether zone `id` is a tram stop's hall, platform or foot.
    pub fn is_tram_stop(&self, id: &str) -> bool {
        self.trams.iter().flat_map(|l| &l.calls_at).any(|s| [station_id(s), platform_id(s), foot_id(s)].iter().any(|i| i == id))
    }

    /// The places `line` runs between: the one over each stop's hall, in the line's order.
    pub fn tram_places(&self, line: &TramLine) -> Vec<&ShipZone> {
        let over = |stop: &String| {
            let id = station_id(stop);
            let hall = self.zones.iter().find(|z| z.id == id)?;
            let mid = hall.origin_vec() + Vec3::new(hall.body.width, 0.0, hall.body.depth) * 0.5;
            self.zones.iter().find(|z| {
                let on = mid - z.origin_vec();
                on.y < -1.0 && (0.0..=z.body.width).contains(&on.x) && (0.0..=z.body.depth).contains(&on.z)
            })
        };
        line.calls_at.iter().filter_map(over).collect()
    }

    /// What is wrong with the ship's tram lines, if anything: a stop with no platform, stops out of
    /// order or off the line, numbers that cannot run, or cars that would meet on their one track.
    pub fn check_trams(&self) -> Result<(), String> {
        let tracks = self.tram_tracks();
        for line in &self.trams {
            let say = |what: String| Err(format!("tram line {}: {what}", line.id));
            if let Err(e) = line.running.validate() {
                return say(e);
            }
            if line.cars != 1 {
                return say(format!("{} cars on one track", line.cars));
            }
            let Some(t) = tracks.iter().find(|t| t.line.id == line.id) else { return say(format!("a stop of {:?} has no platform aboard", line.calls_at)) };
            if t.stops_m.len() < 2 || t.stops_m.windows(2).any(|w| w[1] - w[0] < f64::from(line.car.length_m)) {
                return say(format!("its stops must lie one after another along the ship, a car's length apart or more: {:?}", t.stops_m));
            }
            for s in &line.calls_at {
                let id = platform_id(s);
                let Some(zone) = self.zones.iter().find(|z| z.id == id) else { continue };
                let z = zone.origin_vec();
                if (z.y - t.from.y).abs() > 0.01 || (z.z - (t.from.z + line.car.width_m * 0.5 + GAP_M)).abs() > 0.01 {
                    return say(format!("{s}'s platform is not on the line"));
                }
                // A rider steps from door to door: one in the platform's glass opposite each of the car's,
                // as wide or wider, and none that opens on the car's side.
                let doors: Vec<(f32, f32)> = crate::door_panels::panel_placements(&zone.body)
                    .iter()
                    .filter(|p| !p.is_window && p.center.z.abs() < 0.2)
                    .map(|p| (p.center.x - zone.body.width * 0.5, p.size.x))
                    .collect();
                let car = &line.car;
                let opposite = |d: &f32| doors.iter().any(|(x, w)| (x - d).abs() <= 0.05 && *w >= car.door_width_m - 0.01);
                if doors.len() != car.doors_at_m.len() || !car.doors_at_m.iter().all(opposite) {
                    return say(format!("the car's doors, {:?} m from its middle and {} m wide, are not opposite {s}'s platform doors (where, how wide): {doors:?}", car.doors_at_m, car.door_width_m));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tram_tests.rs"]
mod tests;
