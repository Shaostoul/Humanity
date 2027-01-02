//! THE NAME OVER EVERY DOOR of the shared places (2027-01-01): where a sign stands over each door of the town centre, the
//! mall and the Commons, and which room it names. Found wanting on the walk through every place aboard: a clothes shop, a
//! tool shop and a medbay were six doors alike, and one had to go in to learn what each is for.
//!
//! THE RULE. A door parts two rooms, or a room and the open. Each side says what is on the other. But of a room one passes through
//! (a hall, the arcade, the square: `Hang::ways_through`), the open among them, nothing is said inside the rooms along it: nobody
//! in the tool shop asks what lies outside its door. Between two of those the smaller is named, on the larger one's side. Several
//! doors side by side into one room have one sign, over the middle one; two parts of one room have none between them, and neither
//! has a gate lower than a person.
//!
//! What a sign looks like: data/ship/door_signs.ron. Drawn by src/engine/door_signs.rs.

use crate::home_structure::{HomeStructure, InteriorWall, Opening, OpeningKind, Zone};
use crate::room_types::whole_room;

/// How large a sign is and how far over its door it hangs, metres, and the rooms one passes through, by their ids or their kinds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hang<'a> {
    pub wide: f32,
    pub tall: f32,
    pub over_door: f32,
    pub ways_through: &'a [String],
}

/// One sign: the room it names (its place in the body's `zones`), the middle of its foot on the wall's face, metres from the
/// body's corner, and the way it faces, (x, z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorSign {
    pub room: usize,
    pub at: (f32, f32, f32),
    pub faces: (f32, f32),
}

/// How far from a wall's face it is asked which room is there, metres: past a skirting and a wall's layers.
const ASKED_M: f32 = 0.45;
/// How near a wall's end or its top a sign may come, metres.
const EDGE_M: f32 = 0.04;
/// A hatch narrower than this, or a gate lower, is no door for a person, metres.
const DOOR_M: (f32, f32) = (0.6, 1.8);

/// What `room` goes by in the data's lists, the closest first: its id, its type, its kind.
pub fn names(room: &Zone) -> impl Iterator<Item = &str> {
    [Some(whole_room(&room.id)), Some(room.type_id.as_str()), room.room_type.as_deref()].into_iter().flatten()
}

/// The signs over the doors in the walls of `body`.
pub fn signs(body: &HomeStructure, hang: Hang) -> Vec<DoorSign> {
    body.walls.iter().flat_map(|w| along(body, w, hang)).collect()
}

/// The signs on one wall: of the doors that lead from one side into the same room, the middle one's.
fn along(body: &HomeStructure, wall: &InteriorWall, hang: Hang) -> Vec<DoorSign> {
    let mut doors: Vec<&Opening> = wall.openings.iter().collect();
    doors.sort_by(|a, b| a.at.total_cmp(&b.at));
    // The room a sign names with the side it hangs on, and every one there would be.
    let mut groups: Vec<((usize, bool), Vec<DoorSign>)> = Vec::new();
    for (sign, side) in doors.into_iter().flat_map(|d| over(body, wall, d, hang)) {
        match groups.iter_mut().find(|(of, _)| *of == (sign.room, side)) {
            Some((_, all)) => all.push(sign),
            None => groups.push(((sign.room, side), vec![sign])),
        }
    }
    groups.into_iter().map(|(_, all)| all[all.len() / 2]).collect()
}

/// The signs over one opening, each with the side of the wall it hangs on.
fn over(body: &HomeStructure, wall: &InteriorWall, door: &Opening, hang: Hang) -> Vec<(DoorSign, bool)> {
    let (dx, dz) = (wall.b.0 - wall.a.0, wall.b.1 - wall.a.1);
    let long = crate::det_math::hypot(dx, dz);
    if door.kind != OpeningKind::Door || door.width < DOOR_M.0 || door.height < DOOR_M.1 || long < hang.wide + 2.0 * EDGE_M {
        return Vec::new();
    }
    let (dx, dz) = (dx / long, dz / long);
    let on = |s: f32, out: f32| (wall.a.0 + dx * s - dz * out, wall.a.1 + dz * s + dx * out);
    let (middle, half) = (door.at + door.width * 0.5, wall.total_thickness() * 0.5);
    let beside = |way: f32| {
        let (x, z) = on(middle, way * (half + ASKED_M));
        room_at(body, x, z, wall.base)
    };
    let (left, right) = (beside(1.0), beside(-1.0));
    let same = |a: &Zone, b: &Zone| whole_room(&a.id) == whole_room(&b.id) || a.label == b.label;
    if matches!((left, right), (Some(l), Some(r)) if same(&body.zones[l], &body.zones[r])) {
        return Vec::new();
    }
    let through = |r: Option<usize>| r.map_or(true, |r| names(&body.zones[r]).any(|n| hang.ways_through.iter().any(|w| w == n)));
    let area = |r: Option<usize>| r.map_or(f32::MAX, |r| body.zones[r].size.0 * body.zones[r].size.2);
    // Which of the two is named: on the other's side.
    let (say_left, say_right) = match (through(left), through(right)) {
        (true, true) => (area(left) <= area(right), area(left) > area(right)),
        (left_is, right_is) => (!left_is, !right_is),
    };
    // Over the door, as far along as the wall lets it, and never over the wall's top.
    let s = middle.clamp(hang.wide * 0.5 + EDGE_M, long - hang.wide * 0.5 - EDGE_M);
    let foot = (wall.base + door.sill + door.height + hang.over_door).min(wall.top() - hang.tall - EDGE_M);
    [(say_left, left, -1.0), (say_right, right, 1.0)]
        .into_iter()
        .filter(|(say, ..)| *say)
        .filter_map(|(_, room, way)| {
            let room = room.filter(|&r| !body.zones[r].label.trim().is_empty())?;
            let (x, z) = on(s, way * half);
            Some((DoorSign { room, at: (x, foot, z), faces: (-dz * way, dx * way) }, way > 0.0))
        })
        .collect()
}

/// The room at a spot of the storey whose floor is at `base`: the smallest, where one lies in another.
fn room_at(body: &HomeStructure, x: f32, z: f32, base: f32) -> Option<usize> {
    let holds = |r: &Zone| {
        let (o, s) = (r.origin, r.size);
        x >= o.0 && x <= o.0 + s.0 && z >= o.2 && z <= o.2 + s.2 && (o.1 - base).abs() < 1.0
    };
    let area = |r: &Zone| r.size.0 * r.size.2;
    (0..body.zones.len()).filter(|&i| holds(&body.zones[i])).min_by(|&a, &b| area(&body.zones[a]).total_cmp(&area(&body.zones[b])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ring_plots::SharedPlaces;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn hang(ways_through: &[String]) -> Hang<'_> {
        Hang { wide: 1.28, tall: 0.24, over_door: 0.1, ways_through }
    }

    fn halls() -> Vec<String> {
        ["civic_mall", "square", "town-foyer"].map(String::from).to_vec()
    }

    fn places() -> SharedPlaces {
        SharedPlaces::load(&PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/ship/shared_places.ron loads")
    }

    /// WHO STANDS BEFORE A DOOR OF THE SHIP'S SHARED PLACES READS WHAT IS BEHIND IT: each shop, the medbay, the barracks, the
    /// reading room, the market.
    #[test]
    fn door_signs_name_the_rooms_somebody_looks_for() {
        let halls = halls();
        let mut named: BTreeSet<String> = BTreeSet::new();
        for place in &places().places {
            let body = &place.zone.body;
            named.extend(signs(body, hang(&halls)).iter().map(|s| body.zones[s.room].label.clone()));
        }
        for want in ["Medbay", "Barracks", "Reading room", "Clothing shop", "Garden shop", "Furniture shop", "Apothecary", "Repair shop", "Tool shop", "Provisions market", "First-aid room", "Mending room"] {
            assert!(named.contains(want), "no sign says {want}: there are {named:?}");
        }
    }

    /// NO ROOM SAYS WHAT LIES OUTSIDE ITS DOOR when that is a hall or the square, a door between two rooms says both, and the three doors
    /// of the food hall side by side have one sign.
    #[test]
    fn door_signs_say_nothing_on_the_way_out() {
        let halls = halls();
        let places = places();
        let of = |id: &str| places.places.iter().find(|p| p.zone.id == id).map(|p| &p.zone.body).expect("the place is there");
        let town = of("town-centre");
        let named: Vec<&str> = signs(town, hang(&halls)).iter().map(|s| town.zones[s.room].id.as_str()).collect();
        assert!(named.contains(&"gs-medbay") && named.contains(&"gs-barracks"), "{named:?}");
        for body in places.places.iter().map(|p| &p.zone.body) {
            for s in signs(body, hang(&halls)) {
                let inside = room_at(body, s.at.0 + s.faces.0 * ASKED_M, s.at.2 + s.faces.1 * ASKED_M, 0.0);
                let hall = |r: usize| names(&body.zones[r]).any(|n| halls.iter().any(|h| h == n));
                assert!(!hall(s.room) || inside.map_or(true, hall), "{} is named inside {:?}", body.zones[s.room].label, inside.map(|r| &body.zones[r].label));
            }
        }
        let mall = of("mall");
        let front = signs(mall, hang(&halls)).into_iter().filter(|s| mall.zones[s.room].label == "Food hall").count();
        let doors = mall.walls.iter().flat_map(|w| &w.openings).filter(|o| o.kind == OpeningKind::Door).count();
        assert!((1..=4).contains(&front) && doors > 20, "{front} signs of the food hall, {doors} doors");
    }

    /// EACH HANGS ON ITS WALL, over the door or as near as the wall is high, reaches past no end of it, and looks into another room
    /// than the one it names.
    #[test]
    fn door_signs_hang_on_their_walls_and_look_out_of_the_room_they_name() {
        let halls = halls();
        let hang = hang(&halls);
        let mut counted = 0;
        for place in &places().places {
            let body = &place.zone.body;
            for wall in &body.walls {
                for (door, s) in wall.openings.iter().flat_map(|d| over(body, wall, d, hang).into_iter().map(move |(s, _)| (d, s))) {
                    counted += 1;
                    let long = (wall.b.0 - wall.a.0).hypot(wall.b.1 - wall.a.1);
                    let along = ((s.at.0 - wall.a.0) * (wall.b.0 - wall.a.0) + (s.at.2 - wall.a.1) * (wall.b.1 - wall.a.1)) / long;
                    assert!(along - hang.wide * 0.5 >= 0.0 && along + hang.wide * 0.5 <= long, "{}: past its wall's end", place.zone.id);
                    assert!(s.at.1 + hang.tall <= wall.top() && s.at.1 >= wall.base + door.sill + door.height - 0.25, "{}: {} m high", place.zone.id, s.at.1);
                    assert!((s.faces.0.hypot(s.faces.1) - 1.0).abs() < 1e-3);
                    let before = room_at(body, s.at.0 + s.faces.0 * ASKED_M, s.at.2 + s.faces.1 * ASKED_M, wall.base);
                    assert_ne!(before, Some(s.room), "{}: the sign of {} hangs inside it", place.zone.id, body.zones[s.room].label);
                }
            }
        }
        assert!(counted > 30, "{counted} signs");
    }
}
