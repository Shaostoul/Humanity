//! WHERE THE SHIP'S ROOMS ARE, for whoever asks once per room or home (2026-12-23, ship generator rung F4: many columns of
//! homes open).
//!
//! With the whole ring open the ship has 9,000 rooms and 16,600 homes, and most of what is worked out about it is worked out
//! for each of them: the street a door opens on, the rooms that touch. Looked for in the list, each answer goes past every room, so
//! the whole takes the rooms squared: 26 s for the whole ring. A [`ZoneIndex`] goes past them once and then answers at once.
//!
//! What is worked out about the whole ship makes one and drops it. The game keeps one between frames for what a body asks of the
//! ship as it walks (`BuildArea::ship_zones`), for as long as the ship stays as it is.

use std::collections::HashMap;

#[cfg(feature = "native")]
use crate::room_types::RoomBounds;
use crate::ship_structure::{ShipStructure, ShipZone};

/// How far across a square of [`Near`] is, metres: a home and the street beside it.
const SQUARE_M: f32 = 64.0;

/// A box covering more squares than this is looked at every time (a room somebody made a kilometre wide by hand).
const MOST_SQUARES: i64 = 4096;

/// Which of many boxes lie near a spot of the floor: by the squares of [`SQUARE_M`] each touches.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Near {
    squares: HashMap<(i32, i32), Vec<u32>>,
    wide: Vec<u32>,
}

impl Near {
    /// The squares `b` touches, or None when they are too many to list.
    fn squares_of(b: [f32; 4]) -> Option<impl Iterator<Item = (i32, i32)>> {
        let at = |v: f32| (v / SQUARE_M).floor() as i32;
        let (x0, z0, x1, z1) = (at(b[0].min(b[2])), at(b[1].min(b[3])), at(b[0].max(b[2])), at(b[1].max(b[3])));
        let many = (i64::from(x1) - i64::from(x0) + 1) * (i64::from(z1) - i64::from(z0) + 1);
        (many <= MOST_SQUARES).then(|| (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z))))
    }

    /// Of `boxes`, each its low and its high x and z, metres.
    pub fn of(boxes: impl IntoIterator<Item = [f32; 4]>) -> Self {
        let mut out = Self::default();
        for (i, b) in boxes.into_iter().enumerate() {
            match Self::squares_of(b) {
                Some(all) => all.for_each(|s| out.squares.entry(s).or_default().push(i as u32)),
                None => out.wide.push(i as u32),
            }
        }
        out
    }

    /// Every box that may touch `b` or a hand round it, once each, in the order they were given; some of them do not.
    pub fn around(&self, b: [f32; 4]) -> Vec<usize> {
        const E: f32 = 0.05;
        let b = [b[0].min(b[2]) - E, b[1].min(b[3]) - E, b[0].max(b[2]) + E, b[1].max(b[3]) + E];
        let mut out: Vec<usize> = match Self::squares_of(b) {
            Some(all) => all.filter_map(|s| self.squares.get(&s)).flatten().chain(&self.wide).map(|&i| i as usize).collect(),
            None => self.squares.values().flatten().chain(&self.wide).map(|&i| i as usize).collect(),
        };
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// Where a ship's zones are, worked out once ([`ZoneIndex::of`]) and asked through [`Zones`].
pub struct ZoneIndex {
    by_id: HashMap<String, usize>,
    near: Near,
    /// The zones with a floor slab or a placed piece in them: a few tens, however many homes stand.
    fitted: Vec<usize>,
    zones: usize,
    /// The boxes of the rooms it was given (`with_rooms`), and how many they were. The server has no rooms to ask about.
    #[cfg(feature = "native")]
    rooms: (Near, usize),
}

impl ZoneIndex {
    pub fn of(ship: &ShipStructure) -> Self {
        let mut by_id = HashMap::with_capacity(ship.zones.len());
        for (i, z) in ship.zones.iter().enumerate() {
            // The first of two with one id, as the list finds it.
            by_id.entry(z.id.clone()).or_insert(i);
        }
        Self {
            by_id,
            near: Near::of(ship.zones.iter().map(|z| [z.origin.0, z.origin.2, z.origin.0 + z.body.width, z.origin.2 + z.body.depth])),
            fitted: (0..ship.zones.len()).filter(|&zi| is_fitted(&ship.zones[zi])).collect(),
            zones: ship.zones.len(),
            #[cfg(feature = "native")]
            rooms: (Near::default(), 0),
        }
    }

    /// And where the ship's rooms are, as the game holds them (`RoomTypeRegistry::room_bounds`).
    #[cfg(feature = "native")]
    pub fn with_rooms(mut self, rooms: &[RoomBounds]) -> Self {
        self.rooms = (Near::of(rooms.iter().map(|r| [r.min.x, r.min.z, r.max.x, r.max.z])), rooms.len());
        self
    }

    /// `ship`, asked through this. Of a ship with more or fewer zones than it was made of, by the list.
    pub fn on<'a>(&'a self, ship: &'a ShipStructure) -> Zones<'a> {
        Zones { ship, index: Some(self).filter(|i| i.zones == ship.zones.len()) }
    }
}

fn is_fitted(z: &ShipZone) -> bool {
    !(z.body.floors.is_empty() && z.body.structures.is_empty())
}

/// A ship and where its zones are. Without a [`ZoneIndex`] (`From<&ShipStructure>`: one question on its own, a test) each
/// answer goes through the list; the answers are the same, in the same order.
#[derive(Clone, Copy)]
pub struct Zones<'a> {
    pub ship: &'a ShipStructure,
    index: Option<&'a ZoneIndex>,
}

impl<'a> From<&'a ShipStructure> for Zones<'a> {
    fn from(ship: &'a ShipStructure) -> Self {
        Self { ship, index: None }
    }
}

impl<'a> Zones<'a> {
    /// Zone `id`'s place in the ship's list.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        match self.index {
            Some(i) => i.by_id.get(id).copied(),
            None => self.ship.zone_index(id),
        }
    }

    /// The zones that may touch the box `b` (low and high x and z, metres), in the ship's order: each has still to be looked at.
    pub fn near(&self, b: [f32; 4]) -> Vec<usize> {
        match self.index {
            Some(i) => i.near.around(b),
            None => (0..self.ship.zones.len()).collect(),
        }
    }

    /// The home of somebody else that stands as they built it (shown_home.rs), as a zone after the ship's own: its stairs, floors and
    /// lifts are climbed as those are. It is in no list: its place is the number of the ship's zones.
    fn shown(&self) -> Option<(usize, &'a ShipZone)> {
        self.ship.shown.as_ref().map(|s| (self.ship.zones.len(), &s.zone))
    }

    /// The zones whose footprint may hold the floor point (x, z), with their places in the list; not a home put away.
    pub fn over(&self, x: f32, z: f32) -> impl Iterator<Item = (usize, &'a ShipZone)> + 'a {
        let ship = self.ship;
        self.near([x, z, x, z]).into_iter().filter(move |&zi| !ship.is_away_home(zi)).map(move |zi| (zi, &ship.zones[zi])).chain(self.shown())
    }

    /// The zones with a floor slab or a placed piece in them (stairs, lifts, ladders), with their places in the list; not a
    /// home put away.
    pub fn fitted(&self) -> impl Iterator<Item = (usize, &'a ShipZone)> + 'a {
        let ship = self.ship;
        let (listed, all) = match self.index {
            Some(i) => (&i.fitted[..], 0..0),
            None => (&[][..], 0..ship.zones.len()),
        };
        listed.iter().copied().chain(all).filter(move |&zi| !ship.is_away_home(zi)).map(move |zi| (zi, &ship.zones[zi])).chain(self.shown()).filter(|(_, z)| is_fitted(z))
    }

    /// Those of `rooms` that may stand over the floor point (x, z), in their order.
    #[cfg(feature = "native")]
    pub fn rooms_over<'r>(&self, rooms: &'r [RoomBounds], x: f32, z: f32) -> impl Iterator<Item = &'r RoomBounds> + 'r {
        self.rooms_near(rooms, [x, z, x, z])
    }

    /// Those of `rooms` that may touch the box `b` (low and high x and z, metres), in their order.
    #[cfg(feature = "native")]
    pub fn rooms_near<'r>(&self, rooms: &'r [RoomBounds], b: [f32; 4]) -> impl Iterator<Item = &'r RoomBounds> + 'r {
        let (near, all) = match self.index.filter(|i| i.rooms.1 == rooms.len()) {
            Some(i) => (i.rooms.0.around(b), 0..0),
            None => (Vec::new(), 0..rooms.len()),
        };
        near.into_iter().chain(all).map(move |i| &rooms[i])
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

    /// THE INDEX ANSWERS AS THE LIST DOES, on the shipped ship with your home on it: every zone by its id, every zone's joins
    /// and cuts, every plot's front walk, what is fitted, what stands over a point and which rooms do; and nothing for an id
    /// there is not. Of a ship that has a zone more, the list answers.
    #[test]
    fn the_index_answers_as_the_list_does() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = ShipStructure::load_and_assemble_shipped(&data, Some("r0-33-1")).expect("the shipped ship assembles");
        let rooms = crate::room_types::RoomTypeRegistry::load(&data).room_bounds(&ship.meshes_in_two(None).own.room_info);
        let index = ZoneIndex::of(&ship).with_rooms(&rooms);
        let (made, list) = (index.on(&ship), Zones::from(&ship));
        assert_eq!(made.index_of("nowhere"), None);
        // A machine's zone, asked for alone and among many: the same as the list's, for one there is not and the pod's alias too.
        let rects = ship.zone_rects();
        let many = crate::machines::ZoneRects::of(&rects);
        for id in rects.iter().map(|r| r.id.as_str()).chain(["nowhere"]) {
            let want = crate::machines::resolve_zone_rect(&rects, id);
            assert_eq!((ship.machine_zone(id).as_ref(), many.resolve(id)), (want, want), "{id}'s box");
            assert_eq!(ship.machine_zone_by(&made, id).as_ref(), want, "{id}'s box, by the index");
        }
        let runs = ship.corridor_runs();
        let ids = |it: Vec<(usize, &ShipZone)>| it.into_iter().map(|(zi, _)| zi).collect::<Vec<_>>();
        assert_eq!(ids(made.fitted().collect()), ids(list.fitted().collect()));
        let (mut joins, mut over) = (0, 0);
        for (zi, z) in ship.zones.iter().enumerate() {
            assert_eq!((made.index_of(&z.id), list.index_of(&z.id)), (Some(zi), Some(zi)));
            let (a, b) = (ship.open_span_joins_by(&made, zi), ship.open_span_joins_by(&list, zi));
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "{}'s joins", z.id);
            joins += a.len();
            assert_eq!(format!("{:?}", ship.shell_cuts_by(&made, zi, &runs)), format!("{:?}", ship.shell_cuts_by(&list, zi, &runs)), "{}'s cuts", z.id);
            let at = z.origin_vec() + glam::Vec3::new(z.body.width, 0.0, z.body.depth) * 0.5;
            let holds = |(_, z): &(usize, &ShipZone)| {
                let o = z.origin_vec();
                at.x >= o.x && at.x <= o.x + z.body.width && at.z >= o.z && at.z <= o.z + z.body.depth
            };
            let here = ids(made.over(at.x, at.z).filter(holds).collect());
            assert_eq!(here, ids(list.over(at.x, at.z).filter(holds).collect()), "over {}'s middle", z.id);
            over += here.len();
            let stand = |zones: &Zones| {
                let holds = |r: &&RoomBounds| at.x >= r.min.x && at.x <= r.max.x && at.z >= r.min.z && at.z <= r.max.z;
                zones.rooms_over(&rooms, at.x, at.z).filter(holds).map(|r| r.id.clone()).collect::<Vec<_>>()
            };
            assert_eq!(stand(&made), stand(&list), "the rooms over {}'s middle", z.id);
        }
        assert!(joins > 40 && over >= ship.zones.len(), "the streets join Main Street: {joins}, {over}");
        for p in &ship.plots {
            let design = crate::ship_structure::HomeDesign::built_in_ref(&p.kind);
            assert_eq!(format!("{:?}", ship.plot_door_tube_by(&made, p, design)), format!("{:?}", ship.plot_door_tube_by(&list, p, design)), "{}'s front walk", p.id);
        }
        let mut more = ship.clone();
        more.zones.insert(0, ShipZone { id: "a-new-one".into(), ..ship.zones[0].clone() });
        assert_eq!(index.on(&more).index_of("a-new-one"), Some(0));
    }

    /// NO BOX IS MISSED, wherever it lies and however big: each box that touches another is among those near it, a room far
    /// too big to list is always among them, and they come in the order they were given.
    #[test]
    fn near_misses_no_box_that_touches() {
        let mut boxes: Vec<[f32; 4]> = (0..400).map(|i| (((i * 37) % 200) as f32 * 7.3 - 700.0, ((i * 91) % 160) as f32 * 9.1 - 720.0, (i % 9) as f32 * 11.0)).map(|(x, z, s)| [x, z, x + s, z + 40.0 - s / 3.0]).collect();
        boxes.push([-1.0e7, -1.0e7, 1.0e7, 1.0e7]);
        let near = Near::of(boxes.iter().copied());
        let touch = |a: &[f32; 4], b: &[f32; 4]| a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
        for a in &boxes {
            let found = near.around(*a);
            assert!(found.windows(2).all(|w| w[0] < w[1]), "in order, once each: {found:?}");
            for (i, b) in boxes.iter().enumerate() {
                assert!(!touch(a, b) || found.contains(&i), "{b:?} touches {a:?} and is not found");
            }
        }
        let few = near.around(boxes[0]).len();
        assert!(few < boxes.len() / 4, "{few} of {} are near one of them", boxes.len());
    }
}
