//! A SKY FULL OF SHIPS (docs/design/ship-generator.md section 12): every ship out there as one record of 32 bytes, and
//! the made-up ones that fill the sky for our own tests until real servers do (`data/ship/test_fleet.ron`).
//!
//! What draws, names and lights a ship reads its record and nothing else, so a server's ship takes a made-up one's
//! place by writing its own record there ([`Fleet::put`]). A made-up ship's order comes from its seed
//! ([`TestFleet::order`]) and is an ordinary order of the ship generator's.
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

/// ONE SHIP. The order of the fields is the order of its bytes ([`ShipRecord::to_bytes`]), least byte first, so 160,000
/// of them are 5 MB in memory and on a wire.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShipRecord {
    /// A made-up ship's seed, which makes its order and its name. A server's ship: the start of its id.
    pub seed: u64,
    /// Where on the cloud it flies ([`cloud`]), centimetres, up to 21,474 km each way.
    pub place_cm: [i32; 3],
    /// Its rings' radius and one ring's length, quarter metres, up to 16 km.
    pub radius_q: u16,
    pub ring_q: u16,
    pub rings: u8,
    /// What it has besides rings: [`parts`].
    pub parts: u8,
    /// Which way it points: [`Facing`] in the two low bits, then six bits that lean it.
    pub facing: u8,
    /// How far its clock is ahead of ours, in 256ths of a day.
    pub clock: u8,
    /// Its paint, a row of the file's `hulls`.
    pub hull: u8,
    /// Its sail: the colour's row in the low four bits, how wide in the high four (0 the narrowest).
    pub sail: u8,
    pub state: u8,
    /// How many of its homes are lived in, in 255ths.
    pub lived: u8,
}

const _: () = assert!(std::mem::size_of::<ShipRecord>() == ShipRecord::BYTES);

/// The bits of [`ShipRecord::parts`].
pub mod parts {
    /// The still disc at the stern.
    pub const DISC: u8 = 1;
    /// The tube through the rings' middles.
    pub const SPINE: u8 = 2;
    pub const MAST: u8 = 4;
    pub const SAIL: u8 = 8;
    /// A band with a glass roof; without it a drum with flat ends.
    pub const BAND: u8 = 16;
    /// The fore end of the first ring is glass.
    pub const GLASS_FRONT: u8 = 32;
}

/// Whose ship it is ([`ShipRecord::state`]).
pub mod state {
    /// Nobody's: the place is free and nothing is drawn.
    pub const EMPTY: u8 = 0;
    /// Made up by this computer, for tests.
    pub const MADE_UP: u8 = 1;
    /// A real server's.
    pub const REAL: u8 = 2;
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
        b[20..22].copy_from_slice(&self.radius_q.to_le_bytes());
        b[22..24].copy_from_slice(&self.ring_q.to_le_bytes());
        b[24..32].copy_from_slice(&[self.rings, self.parts, self.facing, self.clock, self.hull, self.sail, self.state, self.lived]);
        b
    }

    pub fn from_bytes(b: &[u8; Self::BYTES]) -> Self {
        let i32_at = |i: usize| i32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        ShipRecord {
            seed: u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
            place_cm: [i32_at(8), i32_at(12), i32_at(16)],
            radius_q: u16::from_le_bytes([b[20], b[21]]),
            ring_q: u16::from_le_bytes([b[22], b[23]]),
            rings: b[24],
            parts: b[25],
            facing: b[26],
            clock: b[27],
            hull: b[28],
            sail: b[29],
            state: b[30],
            lived: b[31],
        }
    }

    pub fn has(&self, part: u8) -> bool {
        self.parts & part != 0
    }

    /// Its place in metres ([`cloud`]).
    pub fn place_m(&self) -> DVec3 {
        DVec3::new(f64::from(self.place_cm[0]), f64::from(self.place_cm[1]), f64::from(self.place_cm[2])) / 100.0
    }

    pub fn radius_m(&self) -> f64 {
        f64::from(self.radius_q) / 4.0
    }

    /// One ring's length.
    pub fn ring_m(&self) -> f64 {
        f64::from(self.ring_q) / 4.0
    }

    /// The hour aboard when it is `our_hour` aboard ours.
    pub fn hour(&self, our_hour: f64) -> f64 {
        (our_hour + f64::from(self.clock) * 24.0 / 256.0).rem_euclid(24.0)
    }
}

// ─────────────────────────────── The file ───────────────────────────────

/// `data/ship/test_fleet.ron`, as its comments say.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestFleet {
    pub seed: u64,
    pub counts: Vec<u32>,
    pub cloud: cloud::Cloud,
    pub sizes: Vec<SizeRow>,
    pub designs: Vec<Design>,
    pub sail: Sail,
    pub hulls: Vec<Hull>,
    pub facing: FacingShares,
    pub people: People,
    pub lamps: Lamps,
    pub inside: (f32, f32, f32),
    pub film: f32,
    pub craft: Craft,
    pub names: Names,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeRow {
    pub share: f64,
    pub radius_m: f64,
    /// From, to, in steps of.
    pub row_pairs: (u64, u64, u64),
    pub cars: (u32, u32),
    pub designs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Design {
    pub id: String,
    pub share: f64,
    pub shape: RingShape,
    pub shield: Shield,
    pub hull_material: String,
    pub head: Head,
    pub tail: Tail,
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
pub struct Hull {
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
pub struct People {
    pub a_home: (f64, f64),
    pub lived_in: (f64, f64),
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

/// What a ship's seed is drawn for. Each has a number of its own, so a new one changes nothing that is there.
#[derive(Clone, Copy)]
enum Draw {
    Size = 1,
    Design = 2,
    Rows = 3,
    Cars = 4,
    Sail = 5,
    SailColor = 6,
    SailWidth = 7,
    Hull = 8,
    Facing = 9,
    Lean = 10,
    Clock = 11,
    Lived = 12,
    People = 13,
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

/// The whole number from `from` to `to` in steps of `by`, both ends among them, that `at` (0 to 1) falls on.
fn whole((from, to, by): (u64, u64, u64), at: f64) -> u64 {
    from + by * (at * ((to - from) / by + 1) as f64) as u64
}

impl TestFleet {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(data_dir.join(TEST_FLEET_FILE)).map_err(|e| format!("data/{TEST_FLEET_FILE}: {e}"))?;
        Self::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Self, String> {
        let fleet: TestFleet = ron::from_str(text).map_err(|e| format!("data/{TEST_FLEET_FILE}: {e}"))?;
        fleet.check().map_err(|e| format!("data/{TEST_FLEET_FILE}: {e}"))?;
        Ok(fleet)
    }

    /// The most ships the file's switch offers.
    pub fn most(&self) -> u32 {
        self.counts.iter().copied().max().unwrap_or(0)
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
        shares("sizes", &mut self.sizes.iter().map(|s| s.share))?;
        shares("designs", &mut self.designs.iter().map(|d| d.share))?;
        shares("hulls", &mut self.hulls.iter().map(|h| h.share))?;
        shares("facing", &mut [self.facing.star, self.facing.path, self.facing.pole].into_iter())?;
        if self.counts.is_empty() || self.counts.iter().any(|c| *c == 0 || *c > MOST_SHIPS) {
            return Err(format!("counts: each is 1 to {MOST_SHIPS}"));
        }
        self.cloud.check(self.most())?;
        let c = &self.craft;
        if c.a_ship > MOST_CRAFT || !(c.wide_m >= 0.0 && (0.0..=1.0).contains(&c.paint) && c.drive_lumens >= 0.0 && c.pushes_m_s2 > 0.0) {
            return Err(format!("craft: up to {MOST_CRAFT} a ship, their numbers 0 or more, paint to 1, and pushes_m_s2 above 0"));
        }
        for s in &self.sizes {
            let r = s.radius_m;
            if !(r >= 1.0 && r <= f64::from(u16::MAX) / 4.0) {
                return Err(format!("sizes: a radius of {r} m; it is 1 to 16,383"));
            }
            if s.row_pairs.0 < 1 || s.row_pairs.1 < s.row_pairs.0 || s.row_pairs.2 < 1 || s.cars.0 < 1 || s.cars.1 < s.cars.0 || s.cars.1 > 127 {
                return Err(format!("sizes, {r} m: row_pairs and cars go from 1 or more to as many or more, and cars to 127"));
            }
            if s.designs.is_empty() {
                return Err(format!("sizes, {r} m: it names no design"));
            }
            for id in &s.designs {
                self.design(id).ok_or_else(|| format!("sizes, {r} m: no design is called \"{id}\""))?;
            }
        }
        let within = |what: &str, (from, to): (f64, f64), least: f64, most: f64| {
            if from >= least && to >= from && to <= most { Ok(()) } else { Err(format!("{what}: from {from} to {to}; it goes from {least} or more up to {most}")) }
        };
        within("sail.rings_wide", self.sail.rings_wide, 1.0, 100.0)?;
        within("people.a_home", self.people.a_home, 0.0, 100.0)?;
        within("people.lived_in", self.people.lived_in, 0.0, 1.0)?;
        within("sail.share", (self.sail.share, self.sail.share), 0.0, 1.0)?;
        within("facing.lean_deg", (self.facing.lean_deg, self.facing.lean_deg), 0.0, 45.0)?;
        within("film", (f64::from(self.film), f64::from(self.film)), 0.0, 1.0)?;
        within("lamps.lumens_a_home", (self.lamps.lumens_a_home, self.lamps.lumens_a_home), 0.0, 1e9)?;
        if self.sail.colors.is_empty() || self.sail.colors.len() > 16 {
            return Err("sail.colors: 1 to 16 of them".into());
        }
        if self.names.first.is_empty() || self.names.second.is_empty() {
            return Err("names: each list needs a word".into());
        }
        Ok(())
    }

    fn design(&self, id: &str) -> Option<&Design> {
        self.designs.iter().find(|d| d.id == id)
    }

    /// The seed of the made-up ship at place `i`.
    pub fn seed_of(&self, i: u32) -> u64 {
        mix(self.seed, &[u64::from(i)])
    }

    /// The size and design a seed draws, its pairs of rows and its pairs of rings.
    fn drawn(&self, seed: u64) -> (&SizeRow, &Design, u64, u32) {
        let size = &self.sizes[share_at(self.sizes.iter().map(|s| s.share), draw(seed, Draw::Size))];
        let among = size.designs.iter().filter_map(|id| self.design(id));
        let at = share_at(among.clone().map(|d| d.share), draw(seed, Draw::Design));
        // `check` holds that every design named is there, so the list is as long as the size's.
        let design = among.clone().nth(at).unwrap_or(&self.designs[0]);
        let rows = whole(size.row_pairs, draw(seed, Draw::Rows));
        let cars = whole((size.cars.0.into(), size.cars.1.into(), 1), draw(seed, Draw::Cars)) as u32;
        (size, design, rows, cars)
    }

    /// A made-up ship's order, which the ship generator builds as it builds any other.
    pub fn order(&self, seed: u64) -> Order {
        let (size, design, rows, cars) = self.drawn(seed);
        Self::order_of(size, design, rows, cars)
    }

    fn order_of(size: &SizeRow, design: &Design, row_pairs: u64, cars: u32) -> Order {
        Order {
            name_key: "dev.test_fleet".into(),
            size: RingSize::RadiusAndRows { radius_m: size.radius_m, row_pairs },
            rings_per_car: 2,
            cars,
            shape: design.shape,
            gravity_g: 1.0,
            shield: design.shield,
            hull_material: design.hull_material.clone(),
            head: design.head,
            tail: design.tail,
        }
    }

    /// Every order this file can make, for the test that asks the generator for each.
    pub fn every_order(&self) -> Vec<Order> {
        let mut all = Vec::new();
        for size in &self.sizes {
            for design in size.designs.iter().filter_map(|id| self.design(id)) {
                let (from, to, by) = size.row_pairs;
                for rows in (from..=to).step_by(by as usize) {
                    all.extend((size.cars.0..=size.cars.1).map(|cars| Self::order_of(size, design, rows, cars)));
                }
            }
        }
        all
    }

    /// The made-up ship with this seed at this place.
    pub fn record(&self, rules: &GenRules, seed: u64, place_m: DVec3) -> ShipRecord {
        let (size, design, rows, cars) = self.drawn(seed);
        let at = |what| draw(seed, what);
        let mut has = 0;
        if design.tail == Tail::Disc {
            has |= parts::DISC;
            if size.radius_m >= rules.spine.from_radius_m {
                has |= parts::SPINE;
            }
            if at(Draw::Sail) < self.sail.share {
                has |= parts::SAIL;
            }
        }
        if design.head == Head::Mast {
            has |= parts::MAST;
        }
        if let RingShape::Band { front, .. } = design.shape {
            has |= parts::BAND;
            if front == crate::ship_gen::Front::Glazed {
                has |= parts::GLASS_FRONT;
            }
        }
        let facing = match share_at([self.facing.star, self.facing.path, self.facing.pole].into_iter(), at(Draw::Facing)) {
            _ if has & parts::SAIL != 0 => Facing::Star,
            0 => Facing::Star,
            1 => Facing::Path,
            _ => Facing::Pole,
        };
        let quarter = |m: f64| (m * 4.0).round().clamp(0.0, f64::from(u16::MAX)) as u16;
        let (from, to) = self.people.lived_in;
        ShipRecord {
            seed,
            place_cm: [place_m.x, place_m.y, place_m.z].map(|m| (m * 100.0).round() as i32),
            radius_q: quarter(size.radius_m),
            ring_q: quarter(sizing::ring_length(rules, size.radius_m, Some(rows))),
            rings: (2 * cars).min(255) as u8,
            parts: has,
            facing: facing as u8 | ((at(Draw::Lean) * 64.0) as u8) << 2,
            clock: (at(Draw::Clock) * 256.0) as u8,
            hull: share_at(self.hulls.iter().map(|h| h.share), at(Draw::Hull)) as u8,
            sail: (at(Draw::SailColor) * self.sail.colors.len() as f64) as u8 | ((at(Draw::SailWidth) * 16.0) as u8) << 4,
            state: state::MADE_UP,
            lived: ((from + (to - from) * at(Draw::Lived)) * 255.0).round() as u8,
        }
    }

    /// Its sail's width, metres; None without one.
    pub fn sail_wide_m(&self, ship: &ShipRecord) -> Option<f64> {
        let (from, to) = self.sail.rings_wide;
        ship.has(parts::SAIL).then(|| 2.0 * ship.radius_m() * (from + (to - from) * f64::from(ship.sail >> 4) / 15.0))
    }

    /// What a ship is called: `before` and one word of each list.
    pub fn name(&self, seed: u64) -> String {
        let word = |list: &[String], what| list[(draw(seed, what) * list.len() as f64) as usize].clone();
        format!("{} {} {}", self.names.before, word(&self.names.first, Draw::First), word(&self.names.second, Draw::Second))
    }

    /// Homes aboard, counted on the generator's own grid: a made-up ship's on its order's, a real one's on its record's.
    pub fn homes(&self, rules: &GenRules, ship: &ShipRecord) -> u64 {
        let (radius_m, length_m) = if ship.state == state::MADE_UP {
            let (size, _, rows, _) = self.drawn(ship.seed);
            (size.radius_m, sizing::ring_length(rules, size.radius_m, Some(rows)))
        } else {
            (ship.radius_m(), ship.ring_m())
        };
        sizing::RingGrid::new(rules, radius_m, length_m).homes * u64::from(ship.rings)
    }

    /// People aboard, of `homes` homes.
    pub fn people(&self, ship: &ShipRecord, homes: u64) -> u64 {
        let (from, to) = self.people.a_home;
        let a_home = from + (to - from) * draw(ship.seed, Draw::People);
        (homes as f64 * f64::from(ship.lived) / 255.0 * a_home).round() as u64
    }
}

// ─────────────────────────────── All of them ───────────────────────────────

/// THE SHIPS OUT THERE, nearest places first. Place `i` is ship number `i + 1`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fleet {
    pub ships: Vec<ShipRecord>,
}

impl Fleet {
    /// The first `count` ships of the made-up fleet. A smaller count gives the first of the same ships.
    pub fn made_up(fleet: &TestFleet, rules: &GenRules, count: u32) -> Fleet {
        let places = fleet.cloud.places(fleet.seed, count.min(fleet.most()));
        Fleet { ships: places.into_iter().enumerate().map(|(i, p)| fleet.record(rules, fleet.seed_of(i as u32), p)).collect() }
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
