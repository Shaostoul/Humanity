//! What happens when something makes a hole: which part it is in, how fast that part loses its air, and
//! what feeds it (2026-12-22; docs/design/ship-life-support.md section 13, rungs 1 and 2).
//!
//! A HULL is parts, a hangar hall of the ship or a room of a derelict station, joined by openings: some
//! nothing shuts, flaps that the air pushes open by itself, and doors. Each is a row of a file a person
//! can edit; the ship's is data/ship/parts.ron, its sizes the ship generator's. A HOLE is one more
//! opening, which something made: its size, the part it is in, what it opens to, what made it and
//! when. Its shape and place are the damage record's (docs/design/ship-geometry.md section 6), by the
//! same number.
//!
//! THE FLOW through an opening is the pressure's: as fast as it can go until the far side holds 53% of
//! the near side's, then less and less until the two are even. Each gas goes by its share, so a room
//! losing its air keeps 21% oxygen to the end, and what a person breathes is told by the oxygen's own
//! pressure (`bad_air`).
//!
//! AT REST. A part under a ring with no hole in it and no air moving holds its ring's air, whatever the
//! ring's plants and people make of it (`Part::still`).
//!
//! CLOCKS. A room empties in real seconds, whatever the game clock's speed: a person has to get out of
//! it. A ring's own air is `ship_air`'s, on the game clock, and it goes down by what the holes under it
//! draw (`Hull::share_left`); here it is a place without end.
//!
//! COST. While every hull is whole and still, reading the two rings' air. With a hole open, the flow through
//! what touches the parts it disturbs, each tick; the tests print what that costs. A shared world's server
//! keeps its ship's holes and sends the list when it changes (`set_ship_holes`), about 150 bytes each.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use humanity_core::ecs::components::SEA_LEVEL_KPA;
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::ship_air::{self, BreathedAir};

/// The ship's parts, under the data folder.
pub const PARTS_FILE: &str = "ship/parts.ron";

/// The ship's own hull.
pub const SHIP: &str = "ship";

/// What is outside every hull, as a part: a hole with this for `to` lets the air out for good.
pub const SPACE: &str = "";

/// DataStore key of the ship's hull as its files give it (`Hull`), put there with the registries.
pub const SHIP_KEY: &str = "ship_hull";

/// DataStore key of the hulls and their holes (`Mutex<Sealing>`), put there once at boot (`register`): the
/// registries are read into a fresh store, so anything kept with them is lost when a file is saved.
pub const STATE_KEY: &str = "sealing";

// -- The flow --------------------------------------------------------------------------

/// Air: how much its heat capacity differs between the two ways of heating it, its gas constant
/// (J/kg K) and the temperature it is taken at (20 C) and stays at.
const GAMMA: f64 = 1.4;
const GAS: f64 = 287.05;
const KELVIN: f64 = 293.15;
/// How much of a rough-edged opening the air really fills.
const EDGE: f64 = 0.6;

/// Speed through the narrowest place, as a share of the root of (gas constant x temperature), for a far
/// side at `r` of the near side's pressure (the compressible flow equation; NASA Glenn, Mass Flow Choking).
fn psi(r: f64) -> f64 {
    let p = |e: f64| crate::det_math::powf(r, e);
    (2.0 * GAMMA / (GAMMA - 1.0) * (p(2.0 / GAMMA) - p((GAMMA + 1.0) / GAMMA))).max(0.0).sqrt()
}

/// The air a hole lets out into nothing, m3 a second for each m2 of it, at the near side's own density:
/// 119. It does not change as the room empties, so a room loses the same share of its air each second.
pub fn out_m3_s_m2() -> f64 {
    let choked = crate::det_math::powf(2.0 / (GAMMA + 1.0), GAMMA / (GAMMA - 1.0));
    EDGE * (GAS * KELVIN).sqrt() * psi(choked)
}

/// The share of that which goes through with the far side at `r` of the near side's pressure: all of it
/// up to 0.53, and none once they are even.
pub fn flow_share(r: f64) -> f64 {
    let choked = crate::det_math::powf(2.0 / (GAMMA + 1.0), GAMMA / (GAMMA - 1.0));
    if r <= choked {
        1.0
    } else if r >= 1.0 {
        0.0
    } else {
        psi(r) / psi(choked)
    }
}

/// The wind at `metres` from a hole of `m2` in a floor or wall, m/s, drawn from all round it on this side.
/// It never passes what blows in the hole itself.
pub fn wind_m_s(m2: f64, metres: f64) -> f64 {
    let out = out_m3_s_m2();
    (out * m2 / (2.0 * std::f64::consts::PI * metres * metres)).min(out)
}

/// A part's air: each gas by its own pressure, kPa.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Air {
    pub o2_kpa: f64,
    pub co2_kpa: f64,
    pub rest_kpa: f64,
}

impl Air {
    pub const NONE: Air = Air { o2_kpa: 0.0, co2_kpa: 0.0, rest_kpa: 0.0 };

    /// Ordinary air holding `o2_pct` percent of oxygen and `co2_ppm` of carbon dioxide.
    pub fn at(pressure_kpa: f64, o2_pct: f64, co2_ppm: f64) -> Self {
        let (o2_kpa, co2_kpa) = (pressure_kpa * o2_pct / 100.0, pressure_kpa * co2_ppm / 1.0e6);
        Air { o2_kpa, co2_kpa, rest_kpa: pressure_kpa - o2_kpa - co2_kpa }
    }

    /// Good air at sea level's pressure.
    pub fn good() -> Self {
        let e = humanity_core::ecs::components::EnvironmentContext::default();
        Air::at(f64::from(e.pressure_kpa), f64::from(e.o2_pct), f64::from(e.co2_ppm))
    }

    pub fn pressure_kpa(&self) -> f64 {
        self.o2_kpa + self.co2_kpa + self.rest_kpa
    }

    fn plus(self, of: Air, times: f64) -> Air {
        Air { o2_kpa: self.o2_kpa + of.o2_kpa * times, co2_kpa: self.co2_kpa + of.co2_kpa * times, rest_kpa: self.rest_kpa + of.rest_kpa * times }
    }
}

// -- Data: a hull's parts --------------------------------------------------------------

/// How big a part is, and with the generator's sizes, how many of it there are.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Size {
    /// Cubic metres, for a hull whose file says it all itself.
    M3(f64),
    /// Every hangar hall under the ship's homes.
    Halls,
    /// Every works strip between two of those halls.
    Strips,
}

/// How many of an opening there are in one part.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Each {
    One,
    /// One for each home over it.
    Home,
    /// One for each of the ramps down from the homes that comes out in it.
    Ramp,
}

/// What an opening does.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Kind {
    /// Nothing shuts it.
    Open,
    /// The air pushes it open by itself, only from the part it opens `to`: it begins at one difference
    /// between the two and stands wide at the other.
    Flap { opens_at_kpa: f64, wide_at_kpa: f64 },
    /// Somebody opens and shuts it. One that does not work stays as it is.
    Door { open: bool, works: bool },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningRow {
    /// The part it opens to: another row's id, "ring" for the ring over it, "" for space.
    pub to: String,
    pub area_m2: f64,
    #[serde(default = "one")]
    pub each: Each,
    pub kind: Kind,
}

fn one() -> Each {
    Each::One
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartRow {
    pub id: String,
    pub size: Size,
    /// The air in it to begin with, where it is not good air.
    #[serde(default)]
    pub air: Option<Air>,
    #[serde(default)]
    pub openings: Vec<OpeningRow>,
}

/// A hull as its file gives it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullData {
    /// One of the fleet's: nobody aboard can hole it on purpose.
    pub fleet: bool,
    pub parts: Vec<PartRow>,
}

impl HullData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for p in &d.parts {
            if d.parts.iter().filter(|q| q.id == p.id).count() > 1 || p.id == SPACE || p.id == RING {
                return Err(format!("part '{}': every part needs a name of its own, not '{RING}' or none", p.id));
            }
            if matches!(p.size, Size::M3(v) if !(v > 0.0 && v.is_finite())) {
                return Err(format!("part '{}': its size must be above 0", p.id));
            }
            for o in &p.openings {
                let flap = matches!(o.kind, Kind::Flap { opens_at_kpa: a, wide_at_kpa: b } if !(a >= 0.0 && b > a));
                if !(o.area_m2 > 0.0 && o.area_m2.is_finite()) || flap {
                    return Err(format!("part '{}': an opening's area_m2 must be above 0, and a flap's wide_at_kpa above its opens_at_kpa", p.id));
                }
            }
        }
        Ok(d)
    }
}

/// What a row of the ship's file calls the ring a part is under.
const RING: &str = "ring";

// -- A hull ----------------------------------------------------------------------------

/// One part of a hull, and the air in it now.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub id: String,
    /// m3; without end for space and a ring, whose air no hole here changes.
    pub m3: f64,
    pub air: Air,
    /// The ring it is under.
    ring: Option<usize>,
    /// No open hole in it, and no air moving. One under a ring holds that ring's air meanwhile. (A strip's
    /// flaps shut with it 2 kPa short of its ring; the rest seeps in, and is not followed.)
    still: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Opening {
    from: usize,
    to: usize,
    m2: f64,
    kind: Kind,
}

/// Where a hall or a strip of the ship stands, in the ship's own frame: along its axis, and out from it.
#[derive(Debug, Clone, PartialEq)]
struct Band {
    part: usize,
    along: (f64, f64),
    out: (f64, f64),
}

/// A hull: its parts, the first of them space, and what joins them.
#[derive(Debug, Clone, PartialEq)]
pub struct Hull {
    /// One of the fleet's own.
    pub fleet: bool,
    parts: Vec<Part>,
    openings: Vec<Opening>,
    bands: Vec<Band>,
    /// Where the ship's own frame stands in the world.
    frame: glam::DVec3,
}

/// One way through for the air this step: from, to, m2 and a flap's two differences.
type Way = (usize, usize, f64, Option<(f64, f64)>);

/// A step is cut into slices, each this share of the time the quickest part would take to lose its air through
/// everything it touches: small enough that two joined rooms empty in the same time at every frame rate.
const SLICE: f64 = 0.01;
/// The most of them, for a step of many minutes: with more to do than that they are longer.
const SLICES: f64 = 2000.0;

/// Below this, in kPa a second, nothing is moving any more.
const STILL_KPA_S: f64 = 1.0e-4;

impl Hull {
    fn new(fleet: bool) -> Self {
        let space = Part { id: SPACE.to_string(), m3: f64::INFINITY, air: Air::NONE, ring: None, still: true };
        Self { fleet, parts: vec![space], openings: Vec::new(), bands: Vec::new(), frame: glam::DVec3::ZERO }
    }

    /// The hull of a file that gives every size itself: a derelict.
    pub fn of(data: &HullData) -> Result<Self, String> {
        let mut hull = Self::new(data.fleet);
        for row in &data.parts {
            let Size::M3(m3) = row.size else { return Err(format!("part '{}': only the ship's own halls and strips take their size from the ship", row.id)) };
            // Rooms that do not start with the same air begin to even out at once.
            hull.parts.push(Part { id: row.id.clone(), m3, air: row.air.unwrap_or_else(Air::good), ring: None, still: false });
        }
        for (i, row) in data.parts.iter().enumerate() {
            for o in &row.openings {
                let to = hull.part(&o.to).ok_or_else(|| format!("part '{}' opens to '{}', which is no part", row.id, o.to))?;
                hull.openings.push(Opening { from: i + 1, to, m2: o.area_m2, kind: o.kind });
            }
        }
        Ok(hull)
    }

    /// The world ship's, from the data folder: a part for each hall and strip under each ring, named
    /// by ring and number from the bow ("hall-1-18"), as the hangars on the map are.
    pub fn of_ship(data_dir: &Path) -> Result<Self, String> {
        let (plan, gen, frame) = humanity_ship::ring_plots::world_plan(data_dir)?;
        humanity_core::embedded_data::load_text_or_embedded(data_dir, PARTS_FILE, |text| Self::under_rings(&HullData::parse(text)?, &plan, &gen, frame))
    }

    fn under_rings(data: &HullData, plan: &humanity_ship::ship_gen::ShipPlan, gen: &humanity_ship::ship_gen::GenData, frame: glam::DVec3) -> Result<Self, String> {
        let mut hull = Self::new(data.fleet);
        hull.frame = frame;
        let stack = &gen.rules.stack;
        let cells = &gen.rules.shared_cells;
        let all: f64 = cells.iter().map(|c| f64::from(c.weight)).sum();
        let ramps_share = cells.iter().filter(|c| c.id == "ramp").map(|c| f64::from(c.weight)).sum::<f64>() / all.max(1.0);
        for (r, ring) in plan.rings.iter().enumerate() {
            let over = hull.parts.len();
            hull.parts.push(Part { id: format!("{RING}-{}", r + 1), m3: f64::INFINITY, air: Air::good(), ring: Some(r), still: true });
            let out = (ring.radius_m + stack.deck_m, ring.radius_m + stack.deck_m + stack.underside_m);
            let end_m2 = std::f64::consts::PI * (out.1 * out.1 - out.0 * out.0);
            for row in &data.parts {
                let halls = match row.size {
                    Size::Halls => true,
                    Size::Strips => false,
                    Size::M3(_) => return Err(format!("part '{}': the ship's parts take their size from the ship", row.id)),
                };
                let bands = ring.grid.underside_bands(stack.hangar_m, halls);
                for (n, &(a, b)) in bands.iter().enumerate() {
                    let part = hull.parts.len();
                    hull.parts.push(Part { id: format!("{}-{}-{}", row.id, r + 1, n + 1), m3: end_m2 * (b - a), air: Air::good(), ring: Some(r), still: true });
                    hull.bands.push(Band { part, along: (ring.x0 + a, ring.x0 + b), out });
                    for o in &row.openings {
                        let to = match o.to.as_str() {
                            RING => over,
                            other => return Err(format!("part '{}' opens to '{other}': the ship's parts open to \"{RING}\" only", row.id)),
                        };
                        // How many there are goes by the part's length along the ring.
                        let share = (b - a) / bands.iter().map(|(a, b)| b - a).sum::<f64>();
                        let count = match o.each {
                            Each::One => 1.0,
                            Each::Home => ring.grid.homes as f64 * share,
                            Each::Ramp => ring.grid.shared as f64 * ramps_share * share,
                        };
                        hull.openings.push(Opening { from: part, to, m2: o.area_m2 * count, kind: o.kind });
                    }
                }
            }
        }
        Ok(hull)
    }

    /// How many halls and strips it has under its rings.
    pub fn below(&self) -> usize {
        self.bands.len()
    }

    fn part(&self, id: &str) -> Option<usize> {
        self.parts.iter().position(|p| p.id == id)
    }

    /// Every part's id, space left out.
    pub fn part_ids(&self) -> impl Iterator<Item = &str> {
        self.parts.iter().skip(1).map(|p| p.id.as_str())
    }

    /// The part this point of the world is in, None topside, outside, or in a hull with no such map.
    fn part_at(&self, p: glam::DVec3) -> Option<usize> {
        let p = p - self.frame;
        let out = (p.y * p.y + p.z * p.z).sqrt();
        let within = |v: f64, (a, b): (f64, f64)| v >= a && v <= b;
        self.bands.iter().find(|b| within(p.x, b.along) && within(out, b.out)).map(|b| b.part)
    }

    /// The ring over `part`, counted from 0 at the bow; None in space, or on another hull.
    pub fn ring_of(&self, part: &str) -> Option<usize> {
        self.parts[self.part(part)?].ring
    }

    /// The pressure in `part` as a share of its ring's `kpa`, once holes of `m2` to space in it have settled (13.3
    /// of the design: a hall does in minutes, its ring in days). 1 for the ring itself.
    pub fn share_left(&self, part: &str, m2: f64, kpa: f64) -> f64 {
        let Some(i) = self.part(part) else { return 0.0 };
        if self.parts[i].m3.is_infinite() {
            return 1.0;
        }
        let over: Vec<&Opening> = self.openings.iter().filter(|o| o.from == i && o.to != 0 && self.parts[o.to].m3.is_infinite()).collect();
        // What comes in from the ring with the part at the share `x`, as m2 of hole straight out of the ring.
        let fed = |x: f64| {
            let under = kpa * (1.0 - x);
            let open = |o: &Opening| match o.kind {
                Kind::Open | Kind::Door { open: true, .. } => o.m2,
                Kind::Door { .. } => 0.0,
                Kind::Flap { opens_at_kpa: a, wide_at_kpa: b } => o.m2 * ((under - a) / (b - a)).clamp(0.0, 1.0),
            };
            flow_share(x) * over.iter().copied().map(open).sum::<f64>()
        };
        // The more is in it the less comes in and the more goes out, so there is one place they meet.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..30 {
            let x = 0.5 * (low + high);
            if fed(x) > m2 * x {
                low = x;
            } else {
                high = x;
            }
        }
        low
    }

    /// The air in part `i` now: its own, or its ring's while it is at rest under one.
    fn air_of(&self, i: usize) -> Air {
        let own = &self.parts[i];
        match own.ring {
            Some(r) if own.still => self.parts.iter().find(|p| p.ring == Some(r)).map_or(own.air, |ring| ring.air),
            _ => own.air,
        }
    }

    /// Part `i` is at rest no more: what it holds is its own from here on.
    fn disturb(&mut self, i: usize) {
        self.parts[i].air = self.air_of(i);
        self.parts[i].still &= self.parts[i].m3.is_infinite();
    }

    /// Everything that lets air through now, and this hull's open holes; but nothing between a part at rest and
    /// its ring, whose air it has.
    fn ways(&self, holes: &[&Hole]) -> Vec<Way> {
        let follows = |i: usize| self.parts[i].still && self.parts[i].ring.is_some();
        let mut ways: Vec<Way> = self
            .openings
            .iter()
            .filter_map(|o| match o.kind {
                Kind::Open | Kind::Door { open: true, .. } => Some((o.from, o.to, o.m2, None)),
                Kind::Door { .. } => None,
                Kind::Flap { opens_at_kpa, wide_at_kpa } => Some((o.from, o.to, o.m2, Some((opens_at_kpa, wide_at_kpa)))),
            })
            .collect();
        ways.retain(|w| !(follows(w.0) && follows(w.1)));
        ways.extend(holes.iter().filter_map(|h| Some((self.part(&h.part)?, self.part(&h.to)?, h.m2, None))));
        ways
    }

    /// `seconds` of air going through `ways`. Gives back how fast each part's pressure was changing at the
    /// end, kPa a second.
    ///
    /// Each slice, every way lets through by the pressures there will be at the slice's END, all of them worked out
    /// together. So two parts come even and never pass each other, and a part fed as fast as it leaks stands where it
    /// should however long the slice is. What leaves one part arrives in the other.
    fn flow(&mut self, ways: &[Way], seconds: f64) -> Vec<f64> {
        let out = out_m3_s_m2();
        let n = self.parts.len();
        // The size of all the ways each part has, m2.
        let mut wide = vec![0.0f64; n];
        for (i, m2) in ways.iter().flat_map(|w| [(w.0, w.2), (w.1, w.2)]) {
            wide[i] += m2;
        }
        let quickest = self.parts.iter().zip(&wide).filter(|(_, m2)| **m2 > 0.0).map(|(p, m2)| p.m3 / (out * m2)).fold(f64::INFINITY, f64::min);
        let slices = (seconds / (SLICE * quickest)).ceil().clamp(1.0, SLICES);
        let step = seconds / slices;
        // One equation for each part whose pressure can move; a ring's and space's stay as they are.
        // The ones with the fewest ways come first, which keeps the sum short in a station of a hundred rooms.
        let mut moving: Vec<usize> = (0..n).filter(|&i| wide[i] > 0.0 && self.parts[i].m3.is_finite()).collect();
        moving.sort_by_key(|&i| ways.iter().filter(|w| w.0 == i || w.1 == i).count());
        let row: Vec<Option<usize>> = (0..n).map(|i| moving.iter().position(|&m| m == i)).collect();
        let last = moving.len();
        let mut eq = vec![vec![0.0f64; last + 1]; last];
        // For each way: which side gives, which takes, m3 a second for each kPa between them, and the difference
        // it opens at.
        let mut going: Vec<(usize, usize, f64, f64)> = Vec::with_capacity(ways.len());
        let (mut leaving, mut change) = (vec![0.0f64; n], vec![Air::NONE; n]);
        for _ in 0..slices as usize {
            going.clear();
            leaving.fill(0.0);
            change.fill(Air::NONE);
            for (r, &i) in moving.iter().enumerate() {
                eq[r].fill(0.0);
                eq[r][r] = self.parts[i].m3 / step;
                eq[r][last] = eq[r][r] * self.parts[i].air.pressure_kpa();
            }
            for &(from, to, m2, flap) in ways {
                let (a, b) = (self.parts[from].air.pressure_kpa(), self.parts[to].air.pressure_kpa());
                let (give, take, high, low) = if a > b { (from, to, a, b) } else { (to, from, b, a) };
                let (share, opens) = match flap {
                    _ if high <= low => continue,
                    None => (1.0, 0.0),
                    Some((opens, _)) if a >= b || b - a <= opens => continue,
                    Some((opens, wide)) => (((b - a - opens) / (wide - opens)).min(1.0), opens),
                };
                let eased = out * m2 * share * flow_share(low / high) * high / (high - low - opens);
                for (this, other, opens) in [(give, take, opens), (take, give, -opens)] {
                    let Some(r) = row[this] else { continue };
                    eq[r][r] += eased;
                    eq[r][last] += eased * opens;
                    match row[other] {
                        Some(c) => eq[r][c] -= eased,
                        None => eq[r][last] += eased * self.parts[other].air.pressure_kpa(),
                    }
                }
                going.push((give, take, eased, opens));
            }
            solve(&mut eq);
            let then = |i: usize| row[i].map_or(self.parts[i].air.pressure_kpa(), |r| eq[r][last]);
            // What goes each way, as m3 of what its giver holds now.
            let m3 = |&(give, take, eased, opens): &(usize, usize, f64, f64)| {
                (eased * (then(give) - then(take) - opens)).max(0.0) * step / self.parts[give].air.pressure_kpa()
            };
            for g in &going {
                leaving[g.0] += m3(g) / self.parts[g.0].m3;
            }
            for g in &going {
                let (give, take) = (&self.parts[g.0], &self.parts[g.1]);
                // Only in a slice so long that a room is swept right through: no more of its old air than it has.
                let went = m3(g) / leaving[g.0].max(1.0);
                change[g.0] = change[g.0].plus(give.air, -went / give.m3);
                change[g.1] = change[g.1].plus(give.air, went / take.m3);
            }
            for (p, c) in self.parts.iter_mut().zip(&change) {
                p.air = p.air.plus(*c, 1.0);
            }
        }
        change.iter().map(|c| c.pressure_kpa().abs() / step).collect()
    }

    /// `seconds` with `holes` open in it.
    fn step(&mut self, holes: &[&Hole], seconds: f64) {
        let holed: Vec<usize> = holes.iter().flat_map(|h| [self.part(&h.part), self.part(&h.to)]).flatten().collect();
        for &i in &holed {
            self.disturb(i);
        }
        if self.parts.iter().all(|p| p.still) {
            return;
        }
        // A part at rest that the air now reaches starts from its ring's.
        for i in 0..self.parts.len() {
            self.parts[i].air = self.air_of(i);
        }
        let speeds = self.flow(&self.ways(holes), seconds);
        for (i, p) in self.parts.iter_mut().enumerate().filter(|(_, p)| p.m3.is_finite()) {
            p.still = speeds[i] <= STILL_KPA_S && !holed.contains(&i);
        }
    }
}

/// Solve `eq`, each row its numbers and then what they come to; the answers are left in the last column. In each
/// row its own number is the largest, so none has to change places.
fn solve(eq: &mut [Vec<f64>]) {
    let last = eq.len();
    for i in 0..last {
        let (done, below) = eq.split_at_mut(i + 1);
        let own = &done[i];
        for r in below.iter_mut().filter(|r| r[i] != 0.0) {
            let times = r[i] / own[i];
            r[i..].iter_mut().zip(&own[i..]).for_each(|(v, o)| *v -= times * o);
        }
    }
    for i in (0..last).rev() {
        let known: f64 = (i + 1..last).map(|j| eq[i][j] * eq[j][last]).sum();
        eq[i][last] = (eq[i][last] - known) / eq[i][i];
    }
}

// -- Holes -----------------------------------------------------------------------------

/// What made a hole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    /// Somebody attacking the hull.
    Attack,
    Debris,
    Accident,
    /// People of the fleet, breaking into it.
    Raid,
}

/// One hole: a few dozen bytes, whatever it looks like.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hole {
    pub id: u32,
    pub hull: String,
    /// The part it is in, and the one it opens to (`SPACE` for outside).
    pub part: String,
    pub to: String,
    pub m2: f64,
    pub cause: Cause,
    /// The day of the game clock it began on, and the day it was mended, as the ring's other failures
    /// have them (`ship_air::AirEvent`).
    pub began: f64,
    /// The clock's speed, game seconds a real second, from each day on: the first when it was made, and one more for
    /// each time the speed changed while it was open. A hole lets out so much a real second, and a ring's air goes
    /// by the clock, so every game works out the same loss from these.
    pub speeds: Vec<(f64, f64)>,
    pub mended: Option<f64>,
}

impl Hole {
    /// The share of `from..to`, days on the clock, it stood open; and the same with each stretch divided by the
    /// clock's speed in it, which is how much of it was real time.
    pub fn open_share(&self, from: f64, to: f64) -> (f64, f64) {
        let shut = self.mended.unwrap_or(f64::INFINITY).min(to);
        let mut open = (0.0, 0.0);
        for (i, &(since, speed)) in self.speeds.iter().enumerate() {
            let until = self.speeds.get(i + 1).map_or(shut, |next| next.0.min(shut));
            let share = ((until - since.max(from)) / (to - from)).clamp(0.0, 1.0);
            open = (open.0 + share, open.1 + share / speed);
        }
        open
    }

    /// The same as it stands: whole while it is open, nothing once it is mended.
    pub fn open_now(&self) -> (f64, f64) {
        match (self.mended, self.speeds.last()) {
            (None, Some(&(_, speed))) => (1.0, 1.0 / speed),
            _ => (0.0, 0.0),
        }
    }

    /// The clock runs at `now`'s speed from `now` on. True when that is news to an open hole.
    pub fn clock_runs(&mut self, now: Now) -> bool {
        let news = self.mended.is_none() && self.speeds.last().is_some_and(|s| s.1 != now.clock_speed);
        if news {
            self.speeds.push((now.day, now.clock_speed));
        }
        news
    }

    /// Whether every number in it can be worked with: one that came from a server may be anything.
    pub fn makes_sense(&self) -> bool {
        self.m2 > 0.0 && self.m2.is_finite() && !self.speeds.is_empty() && self.speeds.iter().all(|s| s.0.is_finite() && (0.01..=1.0e6).contains(&s.1))
    }
}

/// When something is done: the day of the game clock, and the clock's speed (game seconds a real second).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Now {
    pub day: f64,
    pub clock_speed: f64,
}

/// Why no hole was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoHole {
    /// The hull is the fleet's own, and a person of the fleet would have made it.
    OurOwn,
    /// No such hull, or no such part of it.
    NoSuchPart,
    /// A hole has to have a size.
    NoSize,
    /// The world keeps no more at once.
    TooMany,
}

/// Every hull whose air is followed, and the holes in them.
#[derive(Debug, Default)]
pub struct Sealing {
    hulls: BTreeMap<String, Hull>,
    pub holes: Vec<Hole>,
    last: u32,
    /// The stamp of the ship's hull (`SHIP_KEY`) this follows.
    ship_read: u64,
}

impl Sealing {
    /// Follow a hull's air: the ship's as its files are read, a derelict's while somebody is near it. One
    /// followed already, its file read again, keeps the air its parts have.
    pub fn put(&mut self, id: &str, mut hull: Hull) {
        if let Some(was) = self.hulls.get(id) {
            for p in &mut hull.parts {
                if let Some(old) = was.part(&p.id).map(|i| &was.parts[i]) {
                    (p.air, p.still) = (old.air, old.still);
                }
            }
        }
        self.hulls.insert(id.to_string(), hull);
    }

    /// Stop following a hull, and forget its holes.
    pub fn take_away(&mut self, id: &str) {
        self.hulls.remove(id);
        self.holes.retain(|h| h.hull != id);
    }

    pub fn hull(&self, id: &str) -> Option<&Hull> {
        self.hulls.get(id)
    }

    /// The part of a hull that point `pos` of the world is in.
    pub fn part_name(&self, hull: &str, pos: glam::DVec3) -> Option<String> {
        let h = self.hulls.get(hull)?;
        Some(h.parts[h.part_at(pos)?].id.clone())
    }

    /// Make a hole of `m2` in `part`, open to `to`. THE ONE WAY a hole is made: a hull of the fleet's
    /// refuses one its own people would make (docs/design/alien-invasions.md 4.1).
    pub fn open(&mut self, hull: &str, part: &str, to: &str, m2: f64, cause: Cause, now: Now) -> Result<u32, NoHole> {
        let h = self.hulls.get(hull).ok_or(NoHole::NoSuchPart)?;
        if h.fleet && cause == Cause::Raid {
            return Err(NoHole::OurOwn);
        }
        if part == to || part == SPACE || h.part(part).is_none() || h.part(to).is_none() {
            return Err(NoHole::NoSuchPart);
        }
        if !(m2 > 0.0 && m2.is_finite()) {
            return Err(NoHole::NoSize);
        }
        self.last += 1;
        let (hull, part, to) = (hull.to_string(), part.to_string(), to.to_string());
        self.holes.push(Hole { id: self.last, hull, part, to, m2, cause, began: now.day, speeds: vec![(now.day, now.clock_speed.max(0.01))], mended: None });
        Ok(self.last)
    }

    /// A plate over hole `id`. False when there is no such hole, or it is mended already.
    pub fn mend(&mut self, id: u32, today: f64) -> bool {
        let Some(h) = self.holes.iter_mut().find(|h| h.id == id && h.mended.is_none()) else { return false };
        h.mended = Some(today);
        true
    }

    /// Take `holes` as all of the ship's: what its world's server keeps, or a save.
    pub fn set_ship_holes(&mut self, holes: Vec<Hole>) {
        if self.holes.iter().filter(|h| h.hull == SHIP).eq(&holes) {
            return;
        }
        self.last = holes.iter().map(|h| h.id).max().unwrap_or(0).max(self.last);
        self.holes.retain(|h| h.hull != SHIP);
        self.holes.extend(holes);
    }

    /// Open or shut every door between two parts. False when there is none, or none that works.
    pub fn set_door(&mut self, hull: &str, a: &str, b: &str, to_open: bool) -> bool {
        let Some(h) = self.hulls.get_mut(hull) else { return false };
        let (Some(a), Some(b)) = (h.part(a), h.part(b)) else { return false };
        let mut moved = false;
        for o in h.openings.iter_mut().filter(|o| (o.from, o.to) == (a, b) || (o.from, o.to) == (b, a)) {
            if let Kind::Door { open, works: true } = &mut o.kind {
                *open = to_open;
                moved = true;
            }
        }
        if moved {
            h.disturb(a);
            h.disturb(b);
        }
        moved
    }

    /// `seconds` in every hull that something is moving in.
    pub fn step(&mut self, seconds: f64) {
        if !(seconds > 0.0) {
            return;
        }
        for (id, h) in &mut self.hulls {
            let holes: Vec<&Hole> = self.holes.iter().filter(|x| x.hull == *id && x.mended.is_none()).collect();
            h.step(&holes, seconds);
        }
    }
}

// -- In the game -----------------------------------------------------------------------

/// Put an empty state in the store at boot, before the world runs.
pub fn register(store: &mut DataStore) {
    store.insert(STATE_KEY, Mutex::new(Sealing::default()));
}

/// The ship's own holes, open and mended, when they are not `known`; None when nothing is new.
pub fn ship_holes_unless(data: &DataStore, known: &[Hole]) -> Option<Vec<Hole>> {
    with(data, |s| {
        let ship = || s.holes.iter().filter(|h| h.hull == SHIP);
        (!ship().eq(known)).then(|| ship().cloned().collect())
    })
    .flatten()
}

/// Do `f` to the hulls, the ship's as its files were last read. None where none are followed.
pub fn with<R>(data: &DataStore, f: impl FnOnce(&mut Sealing) -> R) -> Option<R> {
    let mut s = data.get::<Mutex<Sealing>>(STATE_KEY)?.lock().ok()?;
    let read = data.stamp(SHIP_KEY);
    if s.ship_read != read {
        if let Some(hull) = data.get::<Hull>(SHIP_KEY) {
            s.put(SHIP, hull.clone());
        }
        s.ship_read = read;
    }
    Some(f(&mut s))
}

/// The air in part `part` of `hull` as a person there breathes it; None with no such part. Its warmth
/// and damp are the ship's (the damp thinning out with the rest), ordinary ones on another hull.
pub fn part_air(data: &DataStore, hull: &str, part: &str) -> Option<BreathedAir> {
    let (air, ring) = with(data, |s| {
        let h = s.hulls.get(hull)?;
        let i = h.part(part)?;
        Some((h.air_of(i), h.parts[i].ring))
    })??;
    Some(breathed(data, air, ring))
}

/// The air under the ship's homes at `pos` in the world: the hall's or the strip's it is in. None anywhere else.
pub fn air_below(data: &DataStore, pos: glam::DVec3) -> Option<BreathedAir> {
    let (air, ring) = with(data, |s| {
        let h = s.hulls.get(SHIP)?;
        let i = h.part_at(pos)?;
        Some((h.air_of(i), h.parts[i].ring))
    })??;
    Some(breathed(data, air, ring))
}

fn breathed(data: &DataStore, air: Air, ring: Option<usize>) -> BreathedAir {
    let base = humanity_core::ecs::components::EnvironmentContext::default();
    let (temp_c, humidity, over) = ring.and_then(|r| ship_air::ring_air(data, r)).map_or((base.ambient_temp_c, base.relative_humidity, SEA_LEVEL_KPA), |a| (a.temp_c, a.humidity, a.pressure_kpa));
    let kpa = air.pressure_kpa();
    let share = |of: f64| if kpa > 0.0 { of / kpa } else { 0.0 };
    BreathedAir {
        temp_c,
        humidity: if over > 0.0 { humidity * (kpa as f32 / over).min(1.0) } else { 0.0 },
        pressure_kpa: kpa as f32,
        o2_pct: (share(air.o2_kpa) * 100.0) as f32,
        co2_ppm: (share(air.co2_kpa) * 1.0e6) as f32,
    }
}

/// Moves the air of every hull with a hole or an uneven room in it. It runs after the ship's own air.
pub struct SealingSystem;

impl System for SealingSystem {
    fn name(&self) -> &str {
        "SealingSystem"
    }

    fn tick(&mut self, _world: &mut hecs::World, dt: f32, data: &DataStore) {
        with(data, |s| {
            for p in s.hulls.values_mut().flat_map(|h| h.parts.iter_mut()).filter(|p| p.m3.is_infinite()) {
                if let Some(a) = p.ring.and_then(|r| ship_air::ring_air(data, r)) {
                    p.air = Air::at(f64::from(a.pressure_kpa), f64::from(a.o2_pct), f64::from(a.co2_ppm));
                }
            }
            s.step(f64::from(dt));
        });
    }
}

#[cfg(test)]
#[path = "sealing_tests.rs"]
mod tests;
