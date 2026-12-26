//! A SKY FULL OF SHIPS (docs/design/ship-generator.md section 12): every ship out there as one record of 32 bytes, and
//! the made-up ones that fill the sky for our own tests until real servers do (`data/ship/test_fleet.ron`).
//!
//! THE LIST. Ship 1 is ours. Ship n after it is made from the number n and nothing else ([`TestFleet::record`]), so any of
//! them can be made without the ones before it. The list ends when the people aboard come to the file's number
//! ([`TestFleet::ships`]).
//!
//! What draws, names and lights a ship reads its record and nothing else, so a server's ship takes a made-up one's
//! place by writing its own record there ([`Fleet::put`]). Its rings are of a few sizes that nest ([`Tier`]), and each pair
//! of them is an ordinary order of the ship generator's ([`TestFleet::orders`]).
//!
//! Where they fly is [`cloud`].

use std::path::Path;

use glam::DVec3;
use serde::Deserialize;

use crate::ship_gen::{sizing, GenRules, Head, Order, RingShape, RingSize, Shield, Tail};
use crate::town_life::mix;

pub mod cloud;
#[cfg(test)]
mod tests;

/// The made-up fleet, under the data folder.
pub const TEST_FLEET_FILE: &str = "ship/test_fleet.ron";

/// The most ships a fleet file may ask for: what the graphics card's lists are sized by.
pub const MOST_SHIPS: u32 = 1 << 20;

// ─────────────────────────────── One ship ───────────────────────────────

/// ONE SHIP. The order of the fields is the order of its bytes ([`ShipRecord::to_bytes`]), least byte first, so 100,000
/// of them are 3 MB in memory and on a wire.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShipRecord {
    /// A made-up ship's number in the list, which makes everything else here but its place. A server's ship: the start of
    /// its id.
    pub seed: u64,
    /// Where on the cloud it flies ([`cloud`]), centimetres, up to 21,474 km each way.
    pub place_cm: [i32; 3],
    /// Which pairs of rings it has: bit k is the file's tier k, the smallest first. None is a disc out alone.
    pub pairs: u8,
    /// How long all its rings are: a step of the file's `lengths`, from 1.
    pub length: u8,
    /// Its still disc's size: a tier, from 1; 0 without one.
    pub disc: u8,
    /// What its hull is of: a row of the file's `materials`.
    pub material: u8,
    /// What else it has: [`parts`].
    pub parts: u8,
    /// Which way it points: [`Facing`] in the two low bits, then six bits that lean it.
    pub facing: u8,
    /// How far its clock is ahead of ours, in 256ths of a day.
    pub clock: u8,
    /// Its paint, a row of the file's `paints`.
    pub paint: u8,
    /// Its sail: the colour's row in the low four bits, how wide in the high four (0 the narrowest).
    pub sail: u8,
    pub state: u8,
    /// Where its path comes from: [`path`].
    pub path: u16,
}

const _: () = assert!(std::mem::size_of::<ShipRecord>() == ShipRecord::BYTES);

/// The bits of [`ShipRecord::parts`].
pub mod parts {
    /// The tube through the rings' middles.
    pub const SPINE: u8 = 1;
    pub const MAST: u8 = 2;
    pub const SAIL: u8 = 4;
}

/// Whose ship it is ([`ShipRecord::state`]).
pub mod state {
    /// Nobody's: the place is free and nothing is drawn.
    pub const EMPTY: u8 = 0;
    /// Made up by this computer, for tests.
    pub const MADE_UP: u8 = 1;
    /// A real server's.
    pub const REAL: u8 = 2;
    /// The one we are aboard of, ship 1: the world draws it, so the sky does not.
    pub const OURS: u8 = 3;
}

/// Where a ship's path comes from ([`ShipRecord::path`]).
pub mod path {
    /// Its place on the cloud, for good. Ships that fly a figure together, each from one point to the next at a given
    /// time, would have the figure's number here.
    pub const CLOUD: u16 = 0;
}

/// Which way a ship points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Facing {
    /// Its stern to the star.
    Star = 0,
    /// Its length along its path, the bow ahead, as ours.
    Path = 1,
    /// Square to the plane it flies in.
    Pole = 2,
}

impl ShipRecord {
    pub const BYTES: usize = 32;

    pub fn to_bytes(self) -> [u8; Self::BYTES] {
        let mut b = [0; Self::BYTES];
        b[0..8].copy_from_slice(&self.seed.to_le_bytes());
        for (i, p) in self.place_cm.iter().enumerate() {
            b[8 + 4 * i..12 + 4 * i].copy_from_slice(&p.to_le_bytes());
        }
        b[20..30].copy_from_slice(&[self.pairs, self.length, self.disc, self.material, self.parts, self.facing, self.clock, self.paint, self.sail, self.state]);
        b[30..32].copy_from_slice(&self.path.to_le_bytes());
        b
    }

    pub fn from_bytes(b: &[u8; Self::BYTES]) -> Self {
        let i32_at = |i: usize| i32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        ShipRecord {
            seed: u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
            place_cm: [i32_at(8), i32_at(12), i32_at(16)],
            pairs: b[20],
            length: b[21],
            disc: b[22],
            material: b[23],
            parts: b[24],
            facing: b[25],
            clock: b[26],
            paint: b[27],
            sail: b[28],
            state: b[29],
            path: u16::from_le_bytes([b[30], b[31]]),
        }
    }

    pub fn has(&self, part: u8) -> bool {
        self.parts & part != 0
    }

    /// Which rings and disc it has.
    pub fn kind(&self) -> Kind {
        Kind { pairs: self.pairs, length: self.length, disc: self.disc }
    }

    /// Its place in metres ([`cloud`]).
    pub fn place_m(&self) -> DVec3 {
        DVec3::new(f64::from(self.place_cm[0]), f64::from(self.place_cm[1]), f64::from(self.place_cm[2])) / 100.0
    }

    /// The hour aboard when it is `our_hour` aboard ours.
    pub fn hour(&self, our_hour: f64) -> f64 {
        (our_hour + f64::from(self.clock) * 24.0 / 256.0).rem_euclid(24.0)
    }
}

// ─────────────────────────────── The file ───────────────────────────────

/// The most sizes of ring a fleet has, and the most steps its lengths come in: what the graphics card's sums are written for.
pub const MOST_TIERS: usize = 4;
pub const MOST_LENGTHS: usize = 3;

/// `data/ship/test_fleet.ron`, as its comments say.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestFleet {
    pub people: f64,
    pub counts: Vec<u32>,
    pub cloud: cloud::Cloud,
    pub tiers: Vec<Tier>,
    pub ours: Ours,
    pub rings: Vec<RingsRow>,
    pub lengths: Vec<f64>,
    pub discs: Discs,
    pub build: Build,
    pub materials: Vec<Material>,
    pub sail: Sail,
    pub paints: Vec<Paint>,
    pub facing: FacingShares,
    pub people_a_home: f64,
    pub lamps: Lamps,
    pub inside: (f32, f32, f32),
    pub film: f32,
    pub craft: Craft,
    pub names: Names,
    /// Worked out once, when the file is read.
    #[serde(skip)]
    worked_out: WorkedOut,
}

/// One size of ring and disc.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tier {
    pub blocks: u32,
    pub radius_m: f64,
    pub row_pairs: u64,
    pub disc_people: u32,
}

/// Which rings our own ship has.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ours {
    pub blocks: Vec<u32>,
    pub length: u8,
    pub disc: bool,
}

/// So many ships have pairs of rings of these sizes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RingsRow {
    pub share: f64,
    pub blocks: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Discs {
    pub alone: f64,
    pub docked: f64,
}

/// The words of an order that are the same for every ship.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Build {
    pub shape: RingShape,
    pub shield: Shield,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub share: f64,
    pub id: String,
}

/// One ring of a tier at one of the lengths, as the ship generator has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub radius_m: f64,
    pub long_m: f64,
    pub homes: u64,
}

/// The parts of a ship that say who is aboard: the first three bytes of [`ShipRecord`]'s look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Kind {
    pub pairs: u8,
    pub length: u8,
    pub disc: u8,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct WorkedOut {
    /// By tier, then by length.
    rings: Vec<Vec<Ring>>,
    /// `rings` of the file as bits, and ours.
    pairs: Vec<u8>,
    ours: Kind,
    /// The smallest ring that has a spine, metres.
    spine_from_m: f64,
    ships: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sail {
    pub share: f64,
    pub rings_wide: (f64, f64),
    pub colors: Vec<(f32, f32, f32)>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paint {
    pub share: f64,
    pub color: (f32, f32, f32),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FacingShares {
    pub star: f64,
    pub path: f64,
    pub pole: f64,
    pub lean_deg: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamps {
    pub lumens_a_home: f64,
    pub color: (f32, f32, f32),
}

/// The small craft round the ships close by.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Craft {
    pub a_ship: u32,
    pub wide_m: f32,
    pub paint: f32,
    pub drive_lumens: f32,
    pub pushes_m_s2: f32,
}

/// The most craft a ship may have, so the lists of them stay small.
pub const MOST_CRAFT: u32 = 64;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    pub before: String,
    pub first: Vec<String>,
    pub second: Vec<String>,
}

/// What a ship's number is drawn for. Each has a number of its own, so a new one changes nothing that is there.
#[derive(Clone, Copy)]
enum Draw {
    Alone = 1,
    DiscSize = 2,
    Rings = 3,
    Length = 4,
    Docked = 5,
    Material = 6,
    Sail = 7,
    SailColor = 8,
    SailWidth = 9,
    Paint = 10,
    Facing = 11,
    Lean = 12,
    Clock = 13,
    First = 14,
    Second = 15,
}

/// 0 to 1 (never 1), from a ship's seed.
fn draw(seed: u64, what: Draw) -> f64 {
    (mix(seed, &[what as u64]) >> 11) as f64 / (1u64 << 53) as f64
}

/// Which of rows with these shares `at` (0 to 1) falls on.
fn share_at(shares: impl Iterator<Item = f64> + Clone, at: f64) -> usize {
    let mut left = at * shares.clone().sum::<f64>();
    let mut last = 0;
    for (i, share) in shares.enumerate() {
        if share > 0.0 {
            last = i;
            if left < share {
                return i;
            }
            left -= share;
        }
    }
    last
}

/// What the switch offers besides off and all, read without working out the fleet.
pub fn offered(data_dir: &Path) -> Result<Vec<u32>, String> {
    TestFleet::read(data_dir).and_then(|text| TestFleet::parsed(&text)).map(|f| f.counts)
}

impl TestFleet {
    pub fn load(data_dir: &Path, rules: &GenRules) -> Result<Self, String> {
        Self::from_ron(&Self::read(data_dir)?, rules)
    }

    fn read(data_dir: &Path) -> Result<String, String> {
        std::fs::read_to_string(data_dir.join(TEST_FLEET_FILE)).map_err(|e| format!("data/{TEST_FLEET_FILE}: {e}"))
    }

    fn parsed(text: &str) -> Result<Self, String> {
        let fleet: TestFleet = ron::from_str(text).map_err(|e| format!("data/{TEST_FLEET_FILE}: {e}"))?;
        fleet.check().map_err(|e| format!("data/{TEST_FLEET_FILE}: {e}"))?;
        Ok(fleet)
    }

    pub fn from_ron(text: &str, rules: &GenRules) -> Result<Self, String> {
        let mut fleet = Self::parsed(text)?;
        fleet.work_out(rules).map_err(|e| format!("data/{TEST_FLEET_FILE}: {e}"))?;
        Ok(fleet)
    }

    fn check(&self) -> Result<(), String> {
        let shares = |what: &str, s: &mut dyn Iterator<Item = f64>| {
            let all: Vec<f64> = s.collect();
            if all.iter().any(|x| !x.is_finite() || *x < 0.0) || all.iter().sum::<f64>() <= 0.0 {
                return Err(format!("{what}: its shares must be 0 or more, and one of them above 0"));
            }
            // A row's number is one byte of a record.
            if all.len() > 256 {
                return Err(format!("{what}: at most 256 rows"));
            }
            Ok(())
        };
        shares("rings", &mut self.rings.iter().map(|r| r.share))?;
        shares("lengths", &mut self.lengths.iter().copied())?;
        shares("materials", &mut self.materials.iter().map(|m| m.share))?;
        shares("paints", &mut self.paints.iter().map(|p| p.share))?;
        shares("facing", &mut [self.facing.star, self.facing.path, self.facing.pole].into_iter())?;
        if self.counts.contains(&0) {
            return Err("counts: each is 1 or more".into());
        }
        if self.tiers.is_empty() || self.tiers.len() > MOST_TIERS || self.tiers.windows(2).any(|t| t[0].radius_m >= t[1].radius_m) {
            return Err(format!("tiers: 1 to {MOST_TIERS} of them, the smallest first"));
        }
        if self.lengths.len() > MOST_LENGTHS {
            return Err(format!("lengths: at most {MOST_LENGTHS}"));
        }
        for t in &self.tiers {
            if !(t.radius_m >= 1.0 && t.radius_m <= 1e5) || t.row_pairs == 0 || t.row_pairs % self.lengths.len() as u64 != 0 {
                return Err(format!("tiers, {} blocks: a radius up to 100 km, and row_pairs that {} lengths divide evenly", t.blocks, self.lengths.len()));
            }
        }
        let within = |what: &str, (from, to): (f64, f64), least: f64, most: f64| {
            if from >= least && to >= from && to <= most { Ok(()) } else { Err(format!("{what}: from {from} to {to}; it goes from {least} or more up to {most}")) }
        };
        within("people", (self.people, self.people), 1.0, 1e12)?;
        within("people_a_home", (self.people_a_home, self.people_a_home), 0.1, 100.0)?;
        within("discs.alone", (self.discs.alone, self.discs.alone), 0.0, 1.0)?;
        within("discs.docked", (self.discs.docked, self.discs.docked), 0.0, 1.0)?;
        within("sail.rings_wide", self.sail.rings_wide, 1.0, 100.0)?;
        within("sail.share", (self.sail.share, self.sail.share), 0.0, 1.0)?;
        within("facing.lean_deg", (self.facing.lean_deg, self.facing.lean_deg), 0.0, 45.0)?;
        within("film", (f64::from(self.film), f64::from(self.film)), 0.0, 1.0)?;
        within("lamps.lumens_a_home", (self.lamps.lumens_a_home, self.lamps.lumens_a_home), 0.0, 1e9)?;
        let c = &self.craft;
        if c.a_ship > MOST_CRAFT || !(c.wide_m >= 0.0 && (0.0..=1.0).contains(&c.paint) && c.drive_lumens >= 0.0 && c.pushes_m_s2 > 0.0) {
            return Err(format!("craft: up to {MOST_CRAFT} a ship, their numbers 0 or more, paint to 1, and pushes_m_s2 above 0"));
        }
        if self.sail.colors.is_empty() || self.sail.colors.len() > 16 {
            return Err("sail.colors: 1 to 16 of them".into());
        }
        if self.names.first.is_empty() || self.names.second.is_empty() {
            return Err("names: each list needs a word".into());
        }
        Ok(())
    }

    /// The rings' lengths and homes on the generator's own grid, and where the list ends.
    fn work_out(&mut self, rules: &GenRules) -> Result<(), String> {
        let steps = self.lengths.len() as u64;
        let ring = |t: &Tier, step: u64| {
            let long_m = sizing::ring_length(rules, t.radius_m, Some(t.row_pairs * step / steps));
            Ring { radius_m: t.radius_m, long_m, homes: sizing::RingGrid::new(rules, t.radius_m, long_m).homes }
        };
        let bits = |what: &str, blocks: &[u32]| {
            let mut pairs = 0u8;
            for b in blocks {
                let at = self.tiers.iter().position(|t| t.blocks == *b).ok_or_else(|| format!("{what}: no tier has {b} blocks"))?;
                pairs |= 1 << at;
            }
            if pairs == 0 { Err(format!("{what}: a ship needs a pair of rings")) } else { Ok(pairs) }
        };
        let pairs = self.rings.iter().map(|r| bits("rings", &r.blocks)).collect::<Result<Vec<u8>, String>>()?;
        let (o, own) = (&self.ours, bits("ours", &self.ours.blocks)?);
        if o.length == 0 || u64::from(o.length) > steps {
            return Err(format!("ours: its length is a step from 1 to {steps}"));
        }
        self.worked_out = WorkedOut {
            rings: self.tiers.iter().map(|t| (1..=steps).map(|s| ring(t, s)).collect()).collect(),
            pairs,
            ours: Kind { pairs: own, length: o.length, disc: if o.disc { own.ilog2() as u8 + 1 } else { 0 } },
            spine_from_m: rules.spine.from_radius_m,
            ships: 0,
        };
        let (mut aboard, mut ships) = (0.0, 0);
        while aboard < self.people {
            ships += 1;
            if ships > MOST_SHIPS {
                return Err(format!("people: {MOST_SHIPS} ships hold only {aboard:.0}"));
            }
            aboard += self.people(self.kind(u64::from(ships))) as f64;
        }
        self.worked_out.ships = ships;
        self.cloud.check(ships)
    }

    /// How many ships the whole list has, ours among them.
    pub fn ships(&self) -> u32 {
        self.worked_out.ships
    }

    /// Which rings and disc ship `n` of the list has.
    pub fn kind(&self, n: u64) -> Kind {
        if n == OUR_NUMBER {
            return self.worked_out.ours;
        }
        let at = |what| draw(n, what);
        if at(Draw::Alone) < self.discs.alone {
            return Kind { pairs: 0, length: 0, disc: (at(Draw::DiscSize) * self.tiers.len() as f64) as u8 + 1 };
        }
        let pairs = self.worked_out.pairs[share_at(self.rings.iter().map(|r| r.share), at(Draw::Rings))];
        let length = share_at(self.lengths.iter().copied(), at(Draw::Length)) as u8 + 1;
        Kind { pairs, length, disc: if at(Draw::Docked) < self.discs.docked { pairs.ilog2() as u8 + 1 } else { 0 } }
    }

    /// Ship `n` of the list, at this place.
    pub fn record(&self, n: u64, place_m: DVec3) -> ShipRecord {
        let kind = self.kind(n);
        let at = |what| draw(n, what);
        let mut has = 0;
        if kind.disc > 0 && n != OUR_NUMBER && at(Draw::Sail) < self.sail.share {
            has |= parts::SAIL;
        }
        if self.spined(kind) {
            has |= parts::SPINE | parts::MAST;
        }
        let facing = match share_at([self.facing.star, self.facing.path, self.facing.pole].into_iter(), at(Draw::Facing)) {
            _ if n == OUR_NUMBER => Facing::Path,
            _ if has & parts::SAIL != 0 => Facing::Star,
            0 => Facing::Star,
            1 => Facing::Path,
            _ => Facing::Pole,
        };
        ShipRecord {
            seed: n,
            place_cm: [place_m.x, place_m.y, place_m.z].map(|m| (m * 100.0).round() as i32),
            pairs: kind.pairs,
            length: kind.length,
            disc: kind.disc,
            material: share_at(self.materials.iter().map(|m| m.share), at(Draw::Material)) as u8,
            parts: has,
            facing: facing as u8 | ((at(Draw::Lean) * 64.0) as u8) << 2,
            clock: if n == OUR_NUMBER { 0 } else { (at(Draw::Clock) * 256.0) as u8 },
            paint: share_at(self.paints.iter().map(|p| p.share), at(Draw::Paint)) as u8,
            sail: (at(Draw::SailColor) * self.sail.colors.len() as f64) as u8 | ((at(Draw::SailWidth) * 16.0) as u8) << 4,
            state: if n == OUR_NUMBER { state::OURS } else { state::MADE_UP },
            path: path::CLOUD,
        }
    }

    /// Whether a ship of this kind has a spine to its disc, with a mast ahead of it.
    fn spined(&self, kind: Kind) -> bool {
        kind.disc > 0 && self.rings_of(kind).next().is_some_and(|(_, r)| r.radius_m >= self.worked_out.spine_from_m)
    }

    /// The rings of a ship of this kind, the widest first: each pair's tier and one ring of it. A bit or a length the file
    /// has no row for is left out or cut to the longest.
    pub fn rings_of(&self, kind: Kind) -> impl Iterator<Item = (usize, &Ring)> {
        let of = move |tier: usize| {
            let lengths = self.worked_out.rings.get(tier).filter(|_| kind.pairs >> tier & 1 == 1)?;
            lengths.get(usize::from(kind.length).clamp(1, lengths.len()) - 1).map(|r| (tier, r))
        };
        (0..MOST_TIERS).rev().filter_map(of)
    }

    /// The radius of a ship's widest ring, or of the ring its lone disc is made for, metres.
    pub fn radius_m(&self, kind: Kind) -> f64 {
        let disc = usize::from(kind.disc).checked_sub(1).and_then(|t| self.tiers.get(t));
        self.rings_of(kind).next().map(|(_, r)| r.radius_m).or(disc.map(|t| t.radius_m)).unwrap_or(0.0)
    }

    /// The orders the ship generator builds a ship of this kind from, one for each pair of rings, the widest first; the disc,
    /// the spine and the mast are the first one's. A disc out alone is the one of an order whose rings are left out.
    pub fn orders(&self, kind: Kind, material: u8) -> Vec<(usize, Order)> {
        let material = self.materials.get(usize::from(material)).unwrap_or(&self.materials[0]);
        let order = |tier: usize, length: u8, mast: bool| Order {
            name_key: "dev.test_fleet".into(),
            size: RingSize::RadiusAndRows { radius_m: self.tiers[tier].radius_m, row_pairs: self.tiers[tier].row_pairs * u64::from(length) / self.lengths.len() as u64 },
            rings_per_car: 2,
            cars: 1,
            shape: self.build.shape,
            gravity_g: 1.0,
            shield: self.build.shield,
            hull_material: material.id.clone(),
            head: if mast { Head::Mast } else { Head::None },
            tail: if kind.disc > 0 { Tail::Disc } else { Tail::None },
        };
        if kind.pairs == 0 {
            let tier = usize::from(kind.disc).clamp(1, self.tiers.len()) - 1;
            return vec![(tier, order(tier, 1, false))];
        }
        let length = kind.length.clamp(1, self.lengths.len() as u8);
        self.rings_of(kind).enumerate().map(|(i, (tier, _))| (tier, order(tier, length, i == 0 && self.spined(kind)))).collect()
    }

    /// Every kind of ship this file can make.
    pub fn every_kind(&self) -> Vec<Kind> {
        let mut all: Vec<Kind> = (1..=self.tiers.len() as u8).map(|disc| Kind { pairs: 0, length: 0, disc }).collect();
        for &pairs in &self.worked_out.pairs {
            for length in 1..=self.lengths.len() as u8 {
                all.extend([0, pairs.ilog2() as u8 + 1].map(|disc| Kind { pairs, length, disc }));
            }
        }
        all
    }

    /// Its sail's width, metres; None without one.
    pub fn sail_wide_m(&self, ship: &ShipRecord) -> Option<f64> {
        let (from, to) = self.sail.rings_wide;
        ship.has(parts::SAIL).then(|| 2.0 * self.radius_m(ship.kind()) * (from + (to - from) * f64::from(ship.sail >> 4) / 15.0))
    }

    /// What a ship is called: `before` and one word of each list.
    pub fn name(&self, seed: u64) -> String {
        let word = |list: &[String], what| list[(draw(seed, what) * list.len() as f64) as usize].clone();
        format!("{} {} {}", self.names.before, word(&self.names.first, Draw::First), word(&self.names.second, Draw::Second))
    }

    /// Homes aboard, counted on the generator's own grid.
    pub fn homes(&self, kind: Kind) -> u64 {
        self.rings_of(kind).map(|(_, r)| 2 * r.homes).sum()
    }

    /// Who is aboard: so many in every home, or the crew of a disc out alone.
    pub fn people(&self, kind: Kind) -> u64 {
        match self.homes(kind) {
            0 => usize::from(kind.disc).checked_sub(1).and_then(|t| self.tiers.get(t)).map_or(0, |t| u64::from(t.disc_people)),
            homes => (homes as f64 * self.people_a_home).round() as u64,
        }
    }
}

// ─────────────────────────────── All of them ───────────────────────────────

/// Our own ship's number in the list.
pub const OUR_NUMBER: u64 = 1;

/// THE SHIPS OUT THERE, nearest places first. Place `i` is ship number `i + 1`, and ours is the first.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fleet {
    pub ships: Vec<ShipRecord>,
}

impl Fleet {
    /// The first `count` ships of the list, or all of them if it has no more. A smaller count gives the first of the same
    /// ships.
    pub fn made_up(fleet: &TestFleet, count: u32) -> Fleet {
        let places = fleet.cloud.places(count.min(fleet.ships()), fleet.ships());
        Fleet { ships: places.into_iter().enumerate().map(|(i, p)| fleet.record(i as u64 + 1, p)).collect() }
    }

    /// Another ship takes place `i`, a real server's a made-up one's: the one that was there comes back. A record that
    /// names no place (all three 0, where ours is) takes the place it is put in.
    pub fn put(&mut self, i: usize, mut ship: ShipRecord) -> Option<ShipRecord> {
        let there = self.ships.get_mut(i)?;
        if ship.place_cm == [0; 3] {
            ship.place_cm = there.place_cm;
        }
        Some(std::mem::replace(there, ship))
    }
}
