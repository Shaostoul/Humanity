//! THE REFUGE'S OWN AIR (2026-12-22; docs/design/ship-life-support.md 13.9): the steel room at the foot of a home's
//! lift, for when the ship loses its air.
//!
//! It is one more part of the ship's hull, 25 m3, joined to the hall or strip it stands in by its door and by a hand
//! valve beside it (`Hull::take_in`). Shut, it keeps the air it had. The people inside breathe it, the canisters take
//! up their carbon dioxide and the bottle lets in oxygen, each until it is used up.
//!
//! THE DOOR opens by hand only while its two sides are nearly even (`hand`): the valve evens them first.
//!
//! WHOSE. Only the refuge of the home this game keeps is followed (`here`), never the ship's 33,154: about a
//! microsecond a tick while it is shut and still. Two people of one household each see their own count of it.
//!
//! CLOCKS. Air goes through the door and the valve in real seconds, as through a hole; people breathe on the game's
//! clock, as at home.

use std::sync::OnceLock;

use humanity_core::ecs::components::lung_o2_kpa;
use humanity_ship::ship_space::Refuge as Room;

use super::*;

/// Its numbers' path under the data folder.
pub const REFUGE_FILE: &str = "ship/refuge.ron";

/// DataStore key of its numbers (`RefugeData`), put there with the registries.
pub const DATA_KEY: &str = "refuge_data";

/// Its name among the ship's parts.
pub const PART: &str = "refuge";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefugeData {
    pub valve_m2: f64,
    pub door_opens_under_kpa: f64,
    pub door_mixes_s: f64,
    pub canisters_kg: f64,
    pub canisters_keep_kpa: f64,
    pub bottle_kg: f64,
    pub bottle_keep_kpa: f64,
    pub bottle_kg_s: f64,
    pub restock_days: f64,
}

impl RefugeData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let above = [d.valve_m2, d.door_opens_under_kpa, d.door_mixes_s, d.canisters_keep_kpa, d.bottle_keep_kpa, d.bottle_kg_s];
        let none_or_more = [d.canisters_kg, d.bottle_kg, d.restock_days];
        if !above.iter().all(|v| *v > 0.0 && v.is_finite()) || !none_or_more.iter().all(|v| *v >= 0.0 && v.is_finite()) {
            return Err("canisters_kg, bottle_kg and restock_days must be 0 or more, and every other number above 0".to_string());
        }
        Ok(d)
    }

    /// The data folder's copy, else the one built into the exe, said in the log.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, REFUGE_FILE, Self::parse)
    }
}

/// The numbers in force: the game's (`DATA_KEY`), else, in a store without the registries, the file's own.
pub fn numbers(data: &DataStore) -> &RefugeData {
    static READ: OnceLock<RefugeData> = OnceLock::new();
    data.get::<RefugeData>(DATA_KEY).unwrap_or_else(|| READ.get_or_init(|| RefugeData::load(&humanity_core::storage::data_dir()).expect(REFUGE_FILE)))
}

/// What has gone out of the canisters and the bottle, and the day it last did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Used {
    pub canisters_kg: f64,
    pub bottle_kg: f64,
    pub day: f64,
}

/// What a save keeps of it: its air, and what is used up. Its door and its valve are shut when the game starts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub air: Option<Air>,
    #[serde(default)]
    pub used: Used,
}

/// What is kept of a refuge that is not there now, and which one it was: None for a save's, which is the next home's.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Away {
    room: Option<Room>,
    kept: Kept,
}

impl Kept {
    pub fn is_empty(&self) -> bool {
        self.air.is_none()
    }
}

/// The refuge of the home this game keeps.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Refuge {
    room: Room,
    /// Its door and its valve among the hull's openings, once it is in the hull.
    ways: Option<(usize, usize)>,
    /// The air it starts with, until it is in the hull.
    begins: Option<Air>,
    door: f64,
    valve: bool,
    people: u32,
    used: Used,
    /// The day of the game's clock it was last stepped at.
    day: Option<f64>,
}

impl Refuge {
    fn new(room: Room, kept: Kept) -> Self {
        // Shut until now, so whatever has become of the ship it holds the good air it was filled with.
        Self { room, ways: None, begins: Some(kept.air.unwrap_or_else(Air::good)), door: 0.0, valve: false, people: 0, used: kept.used, day: None }
    }

    /// Put it in `hull`, the ship's as its files were just read. True the first time, when it has no air in there yet.
    pub(super) fn join(&mut self, hull: &mut Hull, valve_m2: f64) -> bool {
        self.ways = hull.take_in(&self.room, self.begins.unwrap_or_else(Air::good), valve_m2);
        self.begins.take().is_some()
    }

    /// Its door and its valve as they stand, before the hull's air is moved.
    pub(super) fn before(&self, hull: &mut Hull) {
        let Some((door, valve)) = self.ways else { return };
        for (way, open) in [(door, self.door), (valve, f64::from(u8::from(self.valve)))] {
            hull.openings[way].kind = Kind::Door { open, state: DoorState::Works };
        }
        if self.door > 0.0 || self.valve {
            let i = hull.openings[door].from;
            hull.parts[i].still = false;
        }
    }

    /// What the people in it, the canisters and the bottle do to its air in `seconds`, up to the day `today`. `breath`
    /// is one person's, kg a day: the oxygen taken in and the carbon dioxide given out.
    fn live(&mut self, hull: &mut Hull, d: &RefugeData, breath: (f64, f64), seconds: f64, today: f64, holed: bool) {
        let Some((door, _)) = self.ways else { return };
        let (i, under) = (hull.openings[door].from, hull.openings[door].to);
        let days = self.day.replace(today).map_or(0.0, |was| (today - was).clamp(0.0, 1.0));
        let was = hull.parts[i].air;
        let mut air = was;
        // The pressure a kilogram of a gas brings the room, by the weight of a mole of it in grams.
        let kpa = |kg: f64, g_mol: f64| kg / g_mol * 8.314 * KELVIN / self.room.m3;
        let (o2, co2) = (kpa(1.0, 31.999), kpa(1.0, 44.01));
        let people = f64::from(self.people);
        air.o2_kpa = (air.o2_kpa - people * breath.0 * days * o2).max(0.0);
        air.co2_kpa += people * breath.1 * days * co2;
        if self.door > 0.0 {
            // The wind through it is the hull's own work. With none, the two airs still mix.
            let beyond = hull.air_of(under);
            let share = 1.0 - crate::det_math::exp(-seconds * self.door / d.door_mixes_s);
            let same = if beyond.pressure_kpa() > NOTHING_KPA { air.pressure_kpa() / beyond.pressure_kpa() } else { 0.0 };
            let mixed = |here: f64, there: f64| here + (there * same - here) * share;
            if same > 0.0 {
                air = Air { o2_kpa: mixed(air.o2_kpa, beyond.o2_kpa), co2_kpa: mixed(air.co2_kpa, beyond.co2_kpa), rest_kpa: mixed(air.rest_kpa, beyond.rest_kpa) };
            }
        } else if self.people > 0 && !self.valve {
            let taken = ((air.co2_kpa - d.canisters_keep_kpa) / co2).clamp(0.0, (d.canisters_kg - self.used.canisters_kg).max(0.0));
            let most = (d.bottle_kg_s * seconds.max(days * 86400.0)).min(d.bottle_kg - self.used.bottle_kg).max(0.0);
            let given = ((d.bottle_keep_kpa - air.o2_kpa) / o2).clamp(0.0, most);
            air.co2_kpa -= taken * co2;
            air.o2_kpa += given * o2;
            if taken + given > 0.0 {
                self.used = Used { canisters_kg: self.used.canisters_kg + taken, bottle_kg: self.used.bottle_kg + given, day: today };
            }
        }
        if air != was {
            hull.parts[i].air = air;
        }
        // New ones once it is over. A clock set back starts the wait again.
        self.used.day = self.used.day.min(today);
        if self.used.canisters_kg + self.used.bottle_kg > 0.0 && self.people == 0 && !holed && today - self.used.day >= d.restock_days {
            self.used = Used::default();
        }
    }
}

impl Sealing {
    /// What is kept of the refuge that is there: its air in the hull, or the air it has yet to bring there.
    fn refuge_keeps(&self) -> Option<Away> {
        let r = self.refuge.as_ref()?;
        let in_hull = || self.hulls.get(SHIP).and_then(|h| Some(h.parts[h.part(PART)?].air));
        Some(Away { room: Some(r.room), kept: Kept { air: r.begins.or_else(in_hull), used: r.used } })
    }

    /// The step after the hull's own (`SealingSystem`).
    pub(super) fn refuge_lives(&mut self, d: &RefugeData, breath: (f64, f64), seconds: f64, today: f64) {
        let holed = self.holes.iter().any(|h| h.hull == SHIP && h.mended.is_none());
        if let (Some(r), Some(h)) = (self.refuge.as_mut(), self.hulls.get_mut(SHIP)) {
            r.live(h, d, breath, seconds, today, holed);
        }
    }
}

/// Where the refuge of the home this game keeps is, None with no such home aboard; how many people are in it; and
/// where this person is, None off the ship. Told each step, before the air moves.
pub fn here(data: &DataStore, room: Option<Room>, people: u32, person: Option<glam::DVec3>) {
    with(data, |s| {
        s.person = person;
        if s.refuge.as_ref().map(|r| r.room) != room {
            // A home put away comes back with it as it was, also after another home, whose own starts full. Only the
            // last one is kept: one from before that starts full too.
            let left = s.refuge_keeps();
            s.refuge = room.map(|r| match s.refuge_kept.room {
                Some(was) if was != r => Refuge::new(r, Kept::default()),
                _ => Refuge::new(r, std::mem::take(&mut s.refuge_kept).kept),
            });
            s.refuge_kept = left.unwrap_or(s.refuge_kept);
            // The hull is put together again with it, or without the one that was there.
            s.ship_read = None;
        }
        if let Some(r) = &mut s.refuge {
            r.people = people;
        }
    });
}

/// Its door stands `open`, 0 shut to 1 wide.
pub fn door_stands(data: &DataStore, open: f64) {
    with(data, |s| s.refuge.as_mut().map(|r| r.door = if open.is_finite() { open.clamp(0.0, 1.0) } else { 0.0 }));
}

/// Open or shut the valve.
pub fn turn_valve(data: &DataStore, open: bool) {
    with(data, |s| s.refuge.as_mut().map(|r| r.valve = open));
}

/// What its gauge, its canisters and its bottle show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub inside: Air,
    pub outside: Air,
    pub valve_open: bool,
    /// How much more carbon dioxide the canisters take, and how much oxygen is in the bottle, kg.
    pub canisters_kg: f64,
    pub bottle_kg: f64,
}

impl Reading {
    /// How much higher the pressure is inside than outside, kPa: below 0 when it is lower.
    pub fn more_inside_kpa(&self) -> f64 {
        self.inside.pressure_kpa() - self.outside.pressure_kpa()
    }
}

/// None with no refuge, or before the ship is read.
pub fn reading(data: &DataStore) -> Option<Reading> {
    let d = numbers(data);
    with(data, |s| {
        let (r, h) = (s.refuge.as_ref()?, s.hulls.get(SHIP)?);
        let way = &h.openings[r.ways?.0];
        Some(Reading {
            inside: h.air_of(way.from),
            outside: h.air_of(way.to),
            valve_open: r.valve,
            canisters_kg: (d.canisters_kg - r.used.canisters_kg).max(0.0),
            bottle_kg: (d.bottle_kg - r.used.bottle_kg).max(0.0),
        })
    })?
}

/// What a hand at the door does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    OpenDoor,
    ShutDoor,
    /// The two sides differ, so the door does not move until they are even.
    OpenValve,
    ShutValve,
    /// The same, but nobody can breathe out there, and it would take the air that is in here.
    LetAirOut,
}

/// The door opens while its two sides are nearly even, and only then (13.5, rule 7).
pub fn hand(data: &DataStore, from_inside: bool, door_open: bool) -> Option<Hand> {
    let r = reading(data)?;
    let good = |a: &Air| {
        let kpa = a.pressure_kpa().max(NOTHING_KPA);
        crate::bad_air::breathable(data, lung_o2_kpa((a.o2_kpa / kpa * 100.0) as f32, kpa as f32))
    };
    Some(match r.more_inside_kpa().abs() <= numbers(data).door_opens_under_kpa {
        _ if door_open => Hand::ShutDoor,
        true => Hand::OpenDoor,
        false if r.valve_open => Hand::ShutValve,
        false if from_inside && good(&r.inside) && !good(&r.outside) => Hand::LetAirOut,
        false => Hand::OpenValve,
    })
}

/// What a save keeps of it.
pub fn for_save(data: &DataStore) -> Kept {
    with(data, |s| s.refuge_keeps().unwrap_or(s.refuge_kept).kept).unwrap_or_default()
}

/// Put a saved one back: into the room now, or when there is one.
pub fn restore(data: &DataStore, kept: &Kept) {
    with(data, |s| {
        s.refuge_kept = Away { room: None, kept: *kept };
        // One that is there already begins again with it.
        s.refuge = None;
        s.ship_read = None;
    });
}

#[cfg(test)]
#[path = "refuge_tests.rs"]
mod tests;
