//! A ROOM ON ANOTHER PLATE OF THE RING'S FLOOR, SEEN FROM YOURS (2026-12-25, docs/design/room-gi.md).
//!
//! A ring's floor is laid in flat plates, each turned a little to the next, and what stands on another plate than
//! the eye's is drawn turned with it (`HomeFrame::laid`). The room light knows a room as a box square to the axes,
//! and only moved it: the far end of a room two plates on is drawn a hand higher than its box, so a lamp under the
//! ceiling there hung outside its own room and lit it no more (BUG-NEW-10), and far on the floor of a deep hall at
//! one end, and its ceiling at the other, picked no room at all.
//!
//! WHAT THIS DOES. Each frame a room says how it is turned (`RoomTurn::of`). Its lamps are asked, and sent to the
//! graphics card, as they hang in the room's own box, so its colour is worked out as if you stood on its plate. The
//! box the pixels ask stays square, which costs them nothing; one deep and far enough that its ends pass the pick's
//! own reach is made that much taller.

use glam::Vec3;

use super::light::RoomLight;
use super::room_probes::{light_anchor, RoomBox, ROOM_PICK_MARGIN_M, ROOM_PICK_OFFSET_M};

/// How far an end of a turned room may stand over or under its square box before the pick would miss its floor or
/// ceiling: half a metre in and the margin, less 0.1 m for the box's own thickness of wall and for rounding.
const ENDS_REACH_M: f32 = ROOM_PICK_OFFSET_M + ROOM_PICK_MARGIN_M - 0.1;

/// How a room is moved into render space: its middle's step, and the way its own z runs there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoomTurn {
    /// How far the room's middle is moved.
    pub off: Vec3,
    /// Where the middle comes to stand.
    to: Vec3,
    /// The room's own z in render space: how far up and how far along, of one.
    up: f32,
    along: f32,
}

impl RoomTurn {
    /// `shift` says how far each place is moved from the home frame into render space, so two places of the room say
    /// how it is turned (about x, which is all a ring's plates do).
    pub fn of(room: &RoomBox, shift: &dyn Fn(Vec3) -> Vec3) -> RoomTurn {
        let middle = (room.min + room.max) * 0.5;
        let off = shift(middle);
        // A little in from its ends, which may be the plate's own.
        let end = (room.max.z - room.min.z) * 0.45;
        let at = |z: f32| middle.with_z(z) + shift(middle.with_z(z));
        let way = at(middle.z + end) - at(middle.z - end);
        let long = way.y.hypot(way.z);
        // Level, or no length to tell by.
        if way.y == 0.0 || long <= 1.0e-3 {
            return RoomTurn { off, to: middle + off, up: 0.0, along: 1.0 };
        }
        RoomTurn { off, to: middle + off, up: way.y / long, along: way.z / long }
    }

    /// A direction in render space along the room's own axes.
    fn own_way(&self, d: Vec3) -> Vec3 {
        Vec3::new(d.x, self.along * d.y - self.up * d.z, self.up * d.y + self.along * d.z)
    }

    /// A place in render space, where it would be if the room were only moved.
    pub fn own_place(&self, p: Vec3) -> Vec3 {
        if self.up == 0.0 {
            return p;
        }
        self.to + self.own_way(p - self.to)
    }

    /// A light in render space, as it hangs in the room that is only moved.
    pub fn own_light(&self, l: &RoomLight) -> RoomLight {
        if self.up == 0.0 {
            return *l;
        }
        // A line light's second end rides in `dir` (`cos_outer` under -1.5); any other's is a direction.
        let dir = if l.cos_outer <= -1.5 { self.own_place(l.dir) } else { self.own_way(l.dir) };
        RoomLight { pos: self.own_place(l.pos), dir, ..*l }
    }

    /// The box the pixels ask: moved, and taller where the turn lifts or sinks its ends past the pick's reach.
    pub fn laid(&self, room: &RoomBox) -> RoomBox {
        let mut b = room.shifted(self.off);
        let past = self.up.abs() * (room.max.z - room.min.z) * 0.5 - ENDS_REACH_M;
        if past > 0.0 {
            b.min.y -= past;
            b.max.y += past;
        }
        b
    }
}

/// Each room's lights as `room_probes::assign_lights` gives them in the home frame, with the lights in render space
/// and every room turned as its plate is: the lights whose anchor hangs in it, as indices into `lights`.
pub fn lights_of_turned(rooms: &[RoomBox], turns: &[RoomTurn], lights: &[RoomLight]) -> Vec<Vec<usize>> {
    let anchors: Vec<Vec3> = lights.iter().map(light_anchor).collect();
    rooms
        .iter()
        .zip(turns)
        .map(|(r, t)| {
            let moved = r.shifted(t.off);
            (0..lights.len()).filter(|&i| moved.contains(t.own_place(anchors[i]), 0.05)).collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A room turned about its middle by `turn` radians, as a plate further round the ring stands, and moved.
    fn on_a_plate(turn: f32, off: Vec3) -> impl Fn(Vec3) -> Vec3 {
        move |p: Vec3| {
            let d = p - MIDDLE;
            let (s, c) = (turn.sin(), turn.cos());
            MIDDLE + Vec3::new(d.x, c * d.y + s * d.z, c * d.z - s * d.y) + off - p
        }
    }

    const MIDDLE: Vec3 = Vec3::new(10.0, 1.5, 100.0);

    fn hall(deep: f32) -> RoomBox {
        let half = Vec3::new(4.0, 1.5, deep * 0.5);
        RoomBox { min: MIDDLE - half, max: MIDDLE + half, refl: [[0.5; 3]; 6], lid_transmittance: 0.0, open: false }
    }

    /// Two plates on, the lamp under the ceiling at the far end is the room's, and is sent to the card where it hangs in it:
    /// a lamp, a spot's way down and both ends of a strip. On the eye's own plate nothing is touched.
    #[test]
    fn a_lamp_hangs_in_its_own_room_on_any_plate() {
        let room = hall(20.0);
        let off = Vec3::new(3.0, -2.0, 50.0);
        let lamp = RoomLight::point(Vec3::new(9.0, 2.9, 109.0), [1.0; 3], 1.0, 8.0);
        let mut strip = lamp;
        (strip.dir, strip.cos_outer) = (Vec3::new(11.0, 2.9, 91.0), -2.0);
        let mut spot = lamp;
        (spot.dir, spot.cos_inner, spot.cos_outer) = (Vec3::NEG_Y, 0.9, 0.8);
        for turn in [0.0_f32, 0.028, -0.028, 0.08] {
            let shift = on_a_plate(turn, off);
            let t = RoomTurn::of(&room, &shift);
            let there = |p: Vec3| p + shift(p);
            let way = |d: Vec3| there(MIDDLE + d) - there(MIDDLE);
            let drawn = [
                RoomLight { pos: there(lamp.pos), dir: way(lamp.dir), ..lamp },
                RoomLight { pos: there(strip.pos), dir: there(strip.dir), ..strip },
                RoomLight { pos: there(spot.pos), dir: way(spot.dir), ..spot },
            ];
            assert_eq!(lights_of_turned(&[room.clone()], &[t], &drawn), [[0, 1, 2]], "turned {turn}");
            for (l, home) in drawn.iter().zip([lamp, strip, spot]) {
                let own = t.own_light(l);
                let dir = if home.cos_outer <= -1.5 { home.dir + off } else { home.dir };
                assert!(own.pos.distance(home.pos + off) < 1.0e-3 && own.dir.distance(dir) < 1.0e-3, "turned {turn}: {own:?}");
            }
        }
    }

    /// The far corners of a deep hall's floor and ceiling pick it from far round the ring; a room near by keeps its box.
    #[test]
    fn the_ends_of_a_deep_hall_are_in_its_box() {
        for (deep, turn) in [(52.0_f32, 0.028_f32), (52.0, -0.08), (37.0, 0.05), (12.0, 0.08)] {
            let room = hall(deep);
            let shift = on_a_plate(turn, Vec3::new(3.0, -2.0, 50.0));
            let laid = RoomTurn::of(&room, &shift).laid(&room);
            for z in [room.min.z, room.max.z] {
                for (y, n) in [(room.min.y, Vec3::Y), (room.max.y, Vec3::NEG_Y)] {
                    let q = Vec3::new(10.0, y, z) + n * ROOM_PICK_OFFSET_M;
                    let q = q + shift(q);
                    assert!(laid.outside_distance(q) <= ROOM_PICK_MARGIN_M, "{deep} m deep turned {turn}: {} m out", laid.outside_distance(q));
                }
            }
        }
        let near = hall(12.0);
        let t = RoomTurn::of(&near, &on_a_plate(0.028, Vec3::ZERO));
        assert_eq!(t.laid(&near), near.shifted(t.off));
    }
}
