//! WHERE THE ROOMS STAND (2026-12-27; docs/design/room-gi.md). The room light keeps every room as a box square to its axes: a pixel finds
//! its room by comparing three numbers, and the probes, the windows and the light's own rays all count on it. Aboard the ship the
//! picture's axes are the rooms' own. A town hall on Earth stands turned in the world, up along the ground there, so its rooms keep
//! their own axes and only what goes in is turned: where a point is, which way it faces, the lamps, the Sun and the sky's up.
//! On the graphics card that is `gi_at` and `gi_way` (85-room-gi.wgsl), by the rows of the room table's header.

use super::light::RoomLight;
use glam::{Quat, Vec3};

/// The rooms' axes turned by `turn`, their zero at `at`, both in the picture's space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub turn: Quat,
    pub at: Vec3,
}

impl Stands {
    /// Aboard: as the picture is.
    pub const ABOARD: Self = Self { turn: Quat::IDENTITY, at: Vec3::ZERO };

    /// A point of the picture, in the rooms' axes.
    pub fn place(&self, p: Vec3) -> Vec3 {
        self.turn.inverse() * (p - self.at)
    }

    /// A direction of the picture, in the rooms' axes.
    pub fn way(&self, d: Vec3) -> Vec3 {
        self.turn.inverse() * d
    }

    /// A lamp of the picture, in the rooms' axes. A line of light keeps its second end in `dir`, a place and no direction.
    pub fn lamp(&self, l: &RoomLight) -> RoomLight {
        let dir = if l.cos_outer <= -1.5 { self.place(l.dir) } else { self.way(l.dir) };
        RoomLight { pos: self.place(l.pos), dir, ..*l }
    }

    /// `place` as three rows: a point's dot with each, its fourth number 1 (WGSL `GiHeader.to_rooms`).
    pub fn rows(&self) -> [[f32; 4]; 3] {
        [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| {
            let row = self.turn * axis;
            row.extend(-row.dot(self.at)).to_array()
        })
    }
}

#[cfg(test)]
pub(in crate::renderer) mod tests {
    use super::*;

    /// A hall at Silverdale's slant, turned by 30 degrees on its ground, some way off the picture's zero.
    pub(in crate::renderer) fn a_hall() -> Stands {
        let up = Vec3::new(0.31, 0.74, -0.6).normalize();
        Stands { turn: Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(30f32.to_radians()), at: Vec3::new(12.0, -3.5, 40.0) }
    }

    #[test]
    fn a_point_comes_back_to_where_it_is_in_its_room() {
        let hall = a_hall();
        for p in [Vec3::ZERO, Vec3::new(3.0, 1.5, -7.0), Vec3::new(-20.0, 6.0, 11.0)] {
            let seen = hall.turn * p + hall.at;
            assert!(hall.place(seen).distance(p) < 1.0e-4, "{p} came back as {}", hall.place(seen));
            let rows = hall.rows().map(|r| r[0] * seen.x + r[1] * seen.y + r[2] * seen.z + r[3]);
            assert!(Vec3::from(rows).distance(p) < 1.0e-4, "by the rows {p} is {rows:?}");
        }
        assert_eq!(Stands::ABOARD.rows(), [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]], "aboard nothing is turned");
    }

    /// A ROOM TURNED BY 30 DEGREES IS LIT LIKE THE SAME ROOM UNTURNED: its lamps come in as they hang in it, a sheet's way down
    /// and both ends of a line.
    #[test]
    fn a_turned_rooms_lamps_hang_as_they_do_in_the_room() {
        let hall = a_hall();
        let sheet = RoomLight::sheet(Vec3::new(4.0, 2.9, 5.0), [1.0, 0.9, 0.8], 300.0, 9.0, Vec3::NEG_Y, (0.3, 0.6));
        let line = RoomLight { dir: Vec3::new(6.0, 2.9, 5.0), cos_outer: -2.0, ..RoomLight::point(Vec3::new(2.0, 2.9, 5.0), [1.0; 3], 100.0, 9.0) };
        for (own, is_line) in [(sheet, false), (line, true)] {
            let dir = if is_line { hall.turn * own.dir + hall.at } else { hall.turn * own.dir };
            let back = hall.lamp(&RoomLight { pos: hall.turn * own.pos + hall.at, dir, ..own });
            assert!(back.pos.distance(own.pos) < 1.0e-4 && back.dir.distance(own.dir) < 1.0e-4, "at {} toward {}", back.pos, back.dir);
            assert_eq!((back.color, back.intensity, back.range, back.cos_outer), (own.color, own.intensity, own.range, own.cos_outer));
        }
    }

    /// EVERY WAY INTO A ROOM IS TURNED: whoever asks for a room's light with a point of the picture goes by `gi_at` first. One that
    /// forgot would be right aboard, where nothing is turned, and black or wrong in every hall on Earth.
    #[test]
    fn every_way_into_a_room_is_turned() {
        let read = |f: &str| std::fs::read_to_string(format!("{}/assets/shaders/{f}", env!("HUMANITY_REPO_ROOT"))).unwrap_or_else(|e| panic!("{f}: {e}"));
        let mut seen = 0;
        for f in ["pbr/00-bindings-vertex.wgsl", "pbr/80-fragment-shared.wgsl", "pbr/86-shiny.wgsl", "pbr/90-fragment-main.wgsl", "pbr/96-reflect.wgsl", "lit_air.wgsl"] {
            for (i, l) in read(f).lines().enumerate() {
                let code = l.split("//").next().unwrap_or_default();
                for ask in ["gi_pick_room(", "gi_room_seen(", "gi_room_all_round(", "gi_room_light(", "gi_sample_room(", "room_picture("] {
                    if code.contains(ask) && !code.contains("fn ") {
                        seen += 1;
                        assert!(code.contains("in_room") || code.contains("gi_at("), "{f}:{}: {ask} is given a point of the picture as it is", i + 1);
                    }
                }
            }
        }
        assert!(seen >= 5, "only {seen} places ask: has the shader changed its names?");
        let own = read("pbr/85-room-gi.wgsl").replace('\r', "");
        for f in ["fn pane_room(", "fn room_gi_irradiance(", "fn pane_room_light(", "fn in_a_hall("] {
            let at = own.find(f).unwrap_or_else(|| panic!("85-room-gi.wgsl has {f}"));
            assert!(own[at..at + own[at..].find("\n}").expect("it ends")].contains("gi_at("), "{f} turns what it is given");
        }
    }
}
