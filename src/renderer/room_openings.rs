//! DAYLIGHT THROUGH WINDOWS AND DOORWAYS (2026-12-23, docs/design/room-gi.md "Windows and
//! doorways").
//!
//! WHAT WAS WRONG. A room's own light (renderer/room_probes.rs) came from its lamps and through its
//! roof, and its four walls were whole. So a kitchen with a window onto a sunlit garden was as dark at
//! noon as at midnight, and a dark room beside a lit one took nothing from it through the open door.
//!
//! WHAT IT DOES. Every window and doorway of the home is a rectangle on a face of the room's box, with
//! how much light it passes (a pane what the glass passes, a door how far it stands open) and what is
//! beyond it: the open air, or another room. The probe update (assets/shaders/room_probes_update.wgsl)
//! uses them three ways:
//!
//! - A probe's ray that meets a wall INSIDE one brings back the light beyond it: the sky or the lit
//!   ground along the ray, or the other room's own colour. That colour is the mean light arriving at
//!   its walls, and in a closed room the mean arriving and the mean leaving are one number (form
//!   factors are reciprocal: sum over i and j of A_i F_ij B_j is sum over j of A_j B_j).
//! - The Sun reaches a wall or the floor through one, as through a glass roof.
//! - The room's one ambient colour (`cs_ambient`) takes the light entering at each: the Sun's beam
//!   followed IN from 64 spots of the opening to the face it meets, so the light is smooth as the Sun
//!   moves however small the window; and the outside's mean light over its outward hemisphere, spread
//!   evenly. A face with a hole in it sends back that much less.
//!
//! WHAT IS LEFT OUT. What stands outside a window (the house next door) does not hide the sky from it;
//! a wall that is not square to the room has none; a neighbour's own windows have none.
//!
//! BUDGET (stated before it was built): at most 0.05 ms of graphics time a frame, 32 bytes an opening,
//! nothing sent, saved or kept across runs. The other room's colour is last frame's, as every bounce is.
//!
//! LOCKSTEP: this file is the processor's twin of `gi_opening_at`, `gi_sun_ways`, `gi_beyond` and the
//! openings' part of `cs_ambient`; `the_ambient_row_...` in room_probes_gpu.rs holds the two together.

use glam::Vec3;

use super::room_probes::{face_area, face_normal, sky_dir, trace_box, RoomBox, Sun, AMBIENT_CELLS, AMBIENT_GRID, AMBIENT_SKY_DIRS, FACE_FLOOR, FACE_LID};

/// What is on the other side of a window or doorway.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Beyond {
    /// The open air: the sky over the horizon and the lit ground under it, and the Sun.
    OpenAir,
    /// The halls under a ring's deck (docs/design/ship-network.md): their lamps' light, day and night, and never the Sun.
    Halls,
    /// Another room of the home, by its place in the rooms' list.
    Room(usize),
}

/// One window or doorway of one room (a doorway between two rooms is one of each).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoomOpening {
    pub room: usize,
    /// The rectangle on the room box's own face: `min` and `max` are equal along the face's axis.
    pub min: Vec3,
    pub max: Vec3,
    pub face: usize,
    /// Share of the light that gets through, 0 to 1.
    pub passes: f32,
    pub beyond: Beyond,
    /// Its place in the home's list of doors and windows, whose doors open and shut. None: a side no wall stands on.
    pub panel: Option<usize>,
}

/// How far off an opening's rectangle a point on the wall may be and still count, metres: rounding.
/// WGSL `GI_OPENING_TOL`.
pub const OPENING_TOL_M: f32 = 0.005;

impl RoomOpening {
    pub fn area(&self) -> f32 {
        let s = self.max - self.min;
        s.y * (s.x + s.z)
    }

    pub fn holds(&self, h: Vec3) -> bool {
        h.cmpge(self.min - Vec3::splat(OPENING_TOL_M)).all() && h.cmple(self.max + Vec3::splat(OPENING_TOL_M)).all()
    }

    /// The middle of cell `cell` of its 8 x 8 grid, across then up. WGSL `gi_opening_spot`.
    pub fn spot(&self, cell: u32) -> Vec3 {
        let u = (cell % AMBIENT_GRID) as f32 + 0.5;
        let v = (cell / AMBIENT_GRID) as f32 + 0.5;
        let n = AMBIENT_GRID as f32;
        let s = self.max - self.min;
        self.min + Vec3::new(s.x * u / n, s.y * v / n, s.z * u / n)
    }
}

/// The light outdoors: its mean radiance from overhead and off the ground. The twin's outside, and a
/// ring's deck exactly; over a planet the shader reads the sky's table instead.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Outside {
    pub above: Vec3,
    pub below: Vec3,
    /// The lamps' even light in the halls under the deck, on a floor.
    pub halls: Vec3,
}

/// How much of the halls' light comes from below, off their floors. WGSL `GI_HALL_UNDER`, and `HALL_UNDER` in
/// pbr/80-fragment-shared.wgsl.
pub const HALL_UNDER: f32 = 0.3;

impl Outside {
    /// The halls' light along `d`. WGSL `gi_beyond`.
    pub fn in_halls(&self, d: Vec3) -> Vec3 {
        self.halls * (HALL_UNDER + (1.0 - HALL_UNDER) * (0.5 + 0.5 * d.y))
    }

    pub fn along(&self, d: Vec3) -> Vec3 {
        if d.y > 0.0 {
            self.above
        } else {
            self.below
        }
    }

    /// Its mean over the outward half before `face`, by the cosine. WGSL: `cs_ambient`'s four walls.
    fn before(&self, face: usize) -> Vec3 {
        let out = -face_normal(face);
        let along = |i| {
            let d = sky_dir(i);
            self.along(out * d.y + Vec3::Y.cross(out) * d.x + Vec3::Y * d.z)
        };
        (0..AMBIENT_SKY_DIRS).fold(Vec3::ZERO, |sum, i| sum + along(i)) / AMBIENT_SKY_DIRS as f32
    }
}

/// Which of a room's openings holds `h`, a point of its walls.
pub fn opening_at(openings: &[RoomOpening], h: Vec3) -> Option<&RoomOpening> {
    openings.iter().find(|o| o.holds(h))
}

/// How much of the Sun reaches `h` (on a face with inward normal `n`) through a window or doorway: 0
/// when the way to it meets the wall, or a room. The glass roof's half is `room_probes::sun_path`.
pub fn sun_by_opening(room: &RoomBox, openings: &[RoomOpening], h: Vec3, n: Vec3, sun_dir: Vec3) -> f32 {
    if openings.is_empty() || n.dot(sun_dir) <= 0.0 {
        return 0.0;
    }
    let p = h + n * 1.0e-3;
    let (t, face) = trace_box(p, sun_dir, room.min, room.max);
    if face == FACE_LID || face == FACE_FLOOR {
        return 0.0;
    }
    opening_at(openings, p + sun_dir * t).filter(|o| o.beyond == Beyond::OpenAir).map_or(0.0, |o| o.passes)
}

/// The Sun's flux on each face of the room through its windows and open doors: the beam followed in
/// from 64 spots of each to the face it meets.
pub fn sun_flux(room: &RoomBox, openings: &[RoomOpening], sun: Option<Sun>) -> [Vec3; 6] {
    let mut phi = [Vec3::ZERO; 6];
    let Some(sun) = sun else {
        return phi;
    };
    let light = Vec3::from(sun.color) * sun.intensity;
    for o in openings.iter().filter(|o| o.beyond == Beyond::OpenAir) {
        let inward = face_normal(o.face);
        let faces_it = -inward.dot(sun.dir);
        if faces_it <= 0.0 {
            continue;
        }
        let share = light * (faces_it * o.area() * o.passes / AMBIENT_CELLS as f32);
        for cell in 0..AMBIENT_CELLS {
            let (_, face) = trace_box(o.spot(cell) + inward * 1.0e-3, -sun.dir, room.min, room.max);
            phi[face] += share;
        }
    }
    phi
}

/// What the openings do to each face of the room: the light entering there, as exitance (E over the
/// whole face), and the share of the face that is wall. `others` is every room's own colour.
pub fn faces_with_openings(room: &RoomBox, openings: &[RoomOpening], outside: &Outside, others: &[Vec3]) -> ([Vec3; 6], [f32; 6]) {
    let (mut entering, mut wall) = ([Vec3::ZERO; 6], [1.0f32; 6]);
    for o in openings {
        let share = o.passes * o.area() / face_area(room, o.face).max(1.0e-6);
        let light = match o.beyond {
            Beyond::OpenAir => outside.before(o.face),
            Beyond::Halls => outside.in_halls(-face_normal(o.face)),
            Beyond::Room(i) => others.get(i).copied().unwrap_or(Vec3::ZERO),
        };
        entering[o.face] += light * (share * std::f32::consts::PI);
        wall[o.face] = (wall[o.face] - share).max(0.0);
    }
    (entering, wall)
}

/// The openings as the shader reads them, each moved by what `off` says of its room into render space: a row per room by its own index (its first
/// opening's row and how many), then two rows an opening (its corners; how much it passes; what is
/// beyond it, -1 the open air, -2 the halls under the deck). `openings` in any order; one of a room that is not there is left out.
pub fn pack_openings(openings: &[RoomOpening], rooms: usize, off: impl Fn(usize) -> Vec3) -> Vec<[f32; 4]> {
    let mut rows = vec![[0.0f32; 4]; rooms.max(1)];
    let mut sorted: Vec<&RoomOpening> = openings.iter().filter(|o| o.room < rooms && o.passes > 0.0).collect();
    sorted.sort_by_key(|o| o.room);
    for o in sorted {
        let at = rows.len() as f32;
        let run = &mut rows[o.room];
        if run[1] == 0.0 {
            run[0] = at;
        }
        run[1] += 1.0;
        let off = off(o.room);
        let (a, b) = (o.min + off, o.max + off);
        let beyond = match o.beyond {
            Beyond::OpenAir => -1.0,
            Beyond::Halls => -2.0,
            Beyond::Room(i) => i as f32,
        };
        rows.push([a.x, a.y, a.z, o.passes]);
        rows.push([b.x, b.y, b.z, beyond]);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::super::room_probes::{room_ambient, room_ambient_open, DirectSource, FACE_NEG_X, FACE_NEG_Z, FACE_POS_X};
    use super::*;

    fn kitchen() -> RoomBox {
        RoomBox { min: Vec3::ZERO, max: Vec3::new(4.0, 2.7, 5.0), refl: [[0.6; 3]; 6], lid_transmittance: 0.0, open: false }
    }

    /// A window 1.5 by 1.2 m in the -x wall, its sill 0.9 m up.
    fn window(passes: f32, beyond: Beyond) -> RoomOpening {
        RoomOpening { room: 0, min: Vec3::new(0.0, 0.9, 1.5), max: Vec3::new(0.0, 2.1, 3.0), face: FACE_NEG_X, passes, beyond, panel: Some(0) }
    }

    const DARK: DirectSource = DirectSource::Scene { lights: Vec::new(), sun: None };

    fn sunny(dir: Vec3) -> DirectSource {
        DirectSource::Scene { lights: Vec::new(), sun: Some(Sun { dir: dir.normalize(), color: [1.0; 3], intensity: 2.5 }) }
    }

    /// Noon outdoors lights the room by its window, midnight does not, and a room with no window is
    /// exactly what it was.
    #[test]
    fn a_window_lets_the_day_in() {
        let room = kitchen();
        let day = Outside { above: Vec3::splat(0.3), below: Vec3::splat(0.2), halls: Vec3::ZERO };
        let night = Outside::default();
        let w = [window(0.65, Beyond::OpenAir)];
        let by = |o: &[RoomOpening], out: &Outside| room_ambient_open(&room, o, out, &[], &DARK, &[], |_| Vec3::ZERO);
        let lit = by(&w, &day);
        // What enters is A x T x pi x L = 1.8 x 0.65 x pi x 0.25; each metre of wall gets it over
        // A (1 - rho), and the colour is that over pi, less what goes back out.
        let area = 2.0 * (4.0 * 2.7 + 5.0 * 2.7 + 4.0 * 5.0);
        let rough = 1.8 * 0.65 * 0.25 / (area * 0.4);
        println!("the room {lit}, by hand {rough}");
        assert!((lit.x / rough - 1.0).abs() < 0.15, "{lit} against {rough}");
        assert_eq!(by(&w, &night), Vec3::ZERO);
        assert_eq!(by(&[], &day), Vec3::ZERO);
        let sun = sunny(Vec3::new(-0.6, 0.7, 0.1));
        assert_eq!(room_ambient_open(&room, &[], &day, &[], &sun, &[], |_| Vec3::ZERO), room_ambient(&room, &sun, |_| Vec3::ZERO));
    }

    /// The Sun's beam brings in what falls on the pane, whichever faces it lands on, and nothing from
    /// behind the wall. Seen from the floor, the lit patch is where the beam lands.
    #[test]
    fn the_sun_comes_in_by_the_window() {
        let room = kitchen();
        let w = [window(0.5, Beyond::OpenAir)];
        let dir = Vec3::new(-0.8, 0.6, 0.0);
        let sun = Sun { dir, color: [1.0; 3], intensity: 2.5 };
        let phi = sun_flux(&room, &w, Some(sun));
        let total: f32 = phi.iter().map(|p| p.x).sum();
        assert!((total - 2.5 * 0.8 * 1.8 * 0.5).abs() < 1.0e-4, "what falls on the pane, times the glass: {total}");
        // The beam drops 0.75 m a metre: the sill's edge lands 1.2 m in, the head's 2.8 m in.
        assert!(phi[FACE_FLOOR].x > 0.99 * total, "all of it on the floor: {phi:?}");
        let on = |x: f32, z: f32| sun_by_opening(&room, &w, Vec3::new(x, 0.0, z), Vec3::Y, dir);
        assert_eq!((on(2.0, 2.0), on(1.0, 2.0), on(3.0, 2.0), on(2.0, 3.2)), (0.5, 0.0, 0.0, 0.0));
        let behind = Sun { dir: Vec3::new(0.8, 0.6, 0.0), ..sun };
        assert_eq!(sun_flux(&room, &w, Some(behind)), [Vec3::ZERO; 6]);
        // A window onto the next room has no Sun behind it.
        let inner = [window(1.0, Beyond::Room(1))];
        assert_eq!(sun_flux(&room, &inner, Some(sun)), [Vec3::ZERO; 6]);
        assert_eq!(sun_by_opening(&room, &inner, Vec3::new(2.0, 0.0, 2.0), Vec3::Y, dir), 0.0);
    }

    /// An open door between a lit room and a dark one lights the dark one a little; shut, not at all.
    /// Two rooms alike, joined by a doorway, are each what they would be alone: as much goes as comes.
    #[test]
    fn an_open_door_shares_the_light() {
        let room = kitchen();
        let door = |passes| RoomOpening { room: 0, min: Vec3::new(1.0, 0.0, 0.0), max: Vec3::new(1.9, 2.1, 0.0), face: FACE_NEG_Z, passes, beyond: Beyond::Room(1), panel: Some(0) };
        let lit = Vec3::splat(0.01);
        let by = |o: RoomOpening| room_ambient_open(&room, &[o], &Outside::default(), &[Vec3::ZERO, lit], &DARK, &[], |_| Vec3::ZERO);
        let open = by(door(1.0));
        assert!(open.x > 0.02 * lit.x && open.x < 0.2 * lit.x, "{open}");
        assert_eq!(by(door(0.0)), Vec3::ZERO);
        let same = DirectSource::Uniform(Vec3::ONE);
        let alone = room_ambient(&room, &same, |_| Vec3::ZERO);
        // The walls of a room lit by 1 everywhere send back rho (1/pi + its colour): what the door shows.
        let through = 0.6 * (Vec3::splat(std::f32::consts::FRAC_1_PI) + alone);
        let joined = room_ambient_open(&room, &[door(1.0)], &Outside::default(), &[Vec3::ZERO, through], &same, &[], |_| Vec3::ZERO);
        assert!((joined.x / alone.x - 1.0).abs() < 0.01, "{joined} against {alone}");
    }

    /// The rows name each room's run, leave out what passes nothing, and stand in render space.
    #[test]
    fn the_rows_say_which_room_each_is_in() {
        let mut far = window(1.0, Beyond::Room(0));
        (far.room, far.face) = (2, FACE_POS_X);
        let shut = RoomOpening { passes: 0.0, ..window(0.0, Beyond::OpenAir) };
        let rows = pack_openings(&[far, window(0.65, Beyond::OpenAir), shut, RoomOpening { room: 9, ..far }], 3, |_| Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(rows.len(), 3 + 2 * 2);
        assert_eq!((rows[0], rows[1], rows[2]), ([3.0, 1.0, 0.0, 0.0], [0.0; 4], [5.0, 1.0, 0.0, 0.0]));
        assert_eq!((rows[3], rows[4]), ([10.0, 0.9, 1.5, 0.65], [10.0, 2.1, 3.0, -1.0]));
        assert_eq!(rows[6][3], 0.0);
        assert_eq!(pack_openings(&[], 0, |_| Vec3::ZERO), vec![[0.0; 4]]);
    }
}
